// SPDX-License-Identifier: GPL-3.0-or-later

//! Complete truncated Mac resolver replies over TCP on the same configured peer.
use super::{dns_parse_response, DnsOutcome};
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::os::fd::AsRawFd;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Instant;

#[derive(Clone, Copy)]
pub(super) enum Event {
    Answer,
    Negative,
    Unavailable,
    TcpRetry,
    TcpAnswer,
    TcpNegative,
    TcpUnavailable,
}

impl Event {
    fn first(self, seen: &AtomicU8) -> Option<&'static std::ffi::CStr> {
        let bit = 1 << (self as u8);
        if seen.fetch_or(bit, Ordering::Relaxed) & bit != 0 {
            return None;
        }
        Some(match self {
            Self::Answer => c"answer",
            Self::Negative => c"negative",
            Self::Unavailable => c"unavailable",
            Self::TcpRetry => c"TCP retry",
            Self::TcpAnswer => c"TCP answer",
            Self::TcpNegative => c"TCP negative",
            Self::TcpUnavailable => c"TCP unavailable",
        })
    }

    pub(super) fn note(self) {
        static SEEN: AtomicU8 = AtomicU8::new(0);
        if let Some(label) = self.first(&SEEN) {
            ilog!(kLaunch, "ikernel: Mac DNS: %s", label.as_ptr());
        }
    }
}

// One absolute deadline for UDP, connect, send, TCP length prefix and body.
// Partial reads, EINTR and a slow peer never grant another full timeout.
fn transfer(
    stream: &TcpStream,
    event: libc::c_short,
    deadline: Instant,
    size: usize,
    mut step: impl FnMut(&TcpStream, usize) -> io::Result<usize>,
) -> Option<()> {
    let mut p = libc::pollfd { fd: stream.as_raw_fd(), events: event, revents: 0 };
    let mut off = 0;
    while off < size {
        let left = deadline.checked_duration_since(Instant::now())?;
        match step(stream, off) {
            Ok(0) => return None,
            Ok(n) => off += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                let ms = left.as_nanos().div_ceil(1_000_000) as libc::c_int;
                // SAFETY: stream owns this live descriptor throughout the call.
                let ready = unsafe { libc::poll(&mut p, 1, ms) };
                if ready < 0 && io::Error::last_os_error().kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                if ready <= 0 || p.revents & event == 0 {
                    return None;
                }
            }
            Err(_) => return None,
        }
    }
    Some(())
}

fn exchange(server: SocketAddr, query: &[u8], deadline: Instant) -> Option<Vec<u8>> {
    let stream = TcpStream::connect_timeout(&server, deadline.checked_duration_since(Instant::now())?).ok()?;
    stream.set_nonblocking(true).ok()?;
    let mut request = Vec::with_capacity(query.len() + 2);
    request.extend_from_slice(&u16::try_from(query.len()).ok()?.to_be_bytes());
    request.extend_from_slice(query);
    transfer(&stream, libc::POLLOUT, deadline, request.len(), |mut s, off| s.write(&request[off..]))?;
    let read = |b: &mut [u8]| transfer(&stream, libc::POLLIN, deadline, b.len(), |mut s, off| s.read(&mut b[off..]));
    let mut prefix = [0; 2];
    read(&mut prefix)?;
    let len = usize::from(u16::from_be_bytes(prefix));
    if len < query.len() {
        return None;
    }
    // A DNS frame has a two-byte size. Allocate only for the single TCP retry.
    let mut body = vec![0; len];
    read(&mut body)?;
    Some(body)
}

pub(super) fn retry(server: SocketAddr, query: &[u8], out: &mut [u8], deadline: Instant) -> Option<usize> {
    Event::TcpRetry.note();
    let mut written = 0;
    let outcome = exchange(server, query, deadline).map(|body| dns_parse_response(query, &body, out, &mut written));
    match outcome {
        Some(DnsOutcome::Answers) => Event::TcpAnswer.note(),
        Some(DnsOutcome::AuthoritativeEmpty) => Event::TcpNegative.note(),
        _ => {
            Event::TcpUnavailable.note();
            return None;
        }
    }
    Some(written)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bsd_net::{dns_build_query, dns_exchange, resolve4_linux_dns};
    use std::net::{Ipv4Addr, TcpListener, UdpSocket};
    use std::time::Duration;

    fn answer(query: &[u8], records: u8) -> Vec<u8> {
        let mut bytes = query.to_vec();
        bytes[2] = 0x81;
        bytes[3] = 0x80;
        bytes[7] = records;
        for i in 1..=records {
            bytes.extend_from_slice(&[0xc0, 12, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4, 192, 0, 2, i]);
        }
        bytes
    }

    fn serve(tcp: TcpListener, expected: &[u8], mutate: impl FnOnce(&mut Vec<u8>)) {
        let mut p = libc::pollfd { fd: tcp.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        // SAFETY: the listener owns the descriptor for this bounded wait.
        assert_eq!(unsafe { libc::poll(&mut p, 1, 3000) }, 1);
        let (mut client, _) = tcp.accept().unwrap();
        client.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        let mut prefix = [0; 2];
        client.read_exact(&mut prefix).unwrap();
        assert_eq!(u16::from_be_bytes(prefix) as usize, expected.len());
        let mut query = vec![0; expected.len()];
        client.read_exact(&mut query).unwrap();
        assert_eq!(query, expected);
        let mut response = answer(&query, 32);
        assert!(response.len() > 512);
        mutate(&mut response);
        let size = (response.len() as u16).to_be_bytes();
        client.write_all(&size[..1]).unwrap();
        client.write_all(&size[1..]).unwrap();
        for part in response.chunks(87) {
            client.write_all(part).unwrap();
        }
    }

    #[test]
    fn mac_truncated_udp_retries_same_question_over_tcp_and_honors_output_limit() {
        let tcp = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let server = tcp.local_addr().unwrap();
        let udp = UdpSocket::bind(server).unwrap();
        let worker = std::thread::spawn(move || {
            udp.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            let mut query = [0; 512];
            let (n, client) = udp.recv_from(&mut query).unwrap();
            let mut partial = answer(&query[..n], 1);
            partial[2] |= 0x02;
            *partial.last_mut().unwrap() = 99;
            udp.send_to(&partial, client).unwrap();
            serve(tcp, &query[..n], |_| {});
        });
        let mut out = [0; 8];
        let result = resolve4_linux_dns(b"catalog.test", &mut out, &[server], true, dns_exchange);
        worker.join().unwrap();
        assert_eq!(result, Some(8));
        assert_eq!(out, [192, 0, 2, 1, 192, 0, 2, 2]);
    }

    #[test]
    fn bad_or_unmatched_udp_cannot_trigger_tcp_and_other_clients_keep_udp_only() {
        let tcp = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        tcp.set_nonblocking(true).unwrap();
        for (mac, offset, change) in
            [(true, 0, 1), (true, 2, 0x80), (true, 2, 0x08), (true, 5, 1), (true, 13, 1), (true, 29, 1), (false, 0, 0)]
        {
            let mut out = [0; 4];
            let result = resolve4_linux_dns(b"catalog.test", &mut out, &[tcp.local_addr().unwrap()], mac, |_, q, r| {
                let mut packet = answer(q, 1);
                packet[2] |= 0x02;
                packet[offset] ^= change;
                r[..packet.len()].copy_from_slice(&packet);
                Some(packet.len())
            });
            assert_eq!(result, None);
            assert_eq!(out, [0; 4]);
            assert_eq!(tcp.accept().unwrap_err().kind(), io::ErrorKind::WouldBlock);
        }
    }

    #[test]
    fn invalid_tcp_advances_to_next_configured_peer_and_complete_negatives_are_final() {
        for case in ["id", "question", "again", "short", "servfail", "nodata", "nxdomain"] {
            let tcp = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
            let first = tcp.local_addr().unwrap();
            let second = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
            let (sender, receiver) = std::sync::mpsc::channel::<Vec<u8>>();
            let worker = std::thread::spawn(move || {
                let query = receiver.recv_timeout(Duration::from_secs(3)).unwrap();
                serve(tcp, &query, |r| match case {
                    "id" => r[1] ^= 1,
                    "question" => r[13] ^= 1,
                    "again" => r[2] |= 0x02,
                    "short" => r.truncate(r.len() - 1),
                    "servfail" => r[3] |= 0x02,
                    "nodata" | "nxdomain" => {
                        *r = answer(&query, 0);
                        if case == "nxdomain" {
                            r[3] |= 3;
                        }
                    }
                    _ => unreachable!(),
                });
            });
            let mut attempts = Vec::new();
            let mut out = [0; 4];
            let result = resolve4_linux_dns(b"catalog.test", &mut out, &[first, second], true, |server, q, r| {
                attempts.push(server);
                let mut packet = answer(q, 1);
                if server == first {
                    sender.send(q.to_vec()).unwrap();
                    packet[2] |= 0x02;
                } else {
                    *packet.last_mut().unwrap() = 99;
                }
                r[..packet.len()].copy_from_slice(&packet);
                Some(packet.len())
            });
            worker.join().unwrap();
            if matches!(case, "nodata" | "nxdomain") {
                assert_eq!(result, Some(0));
                assert_eq!(attempts, [first]);
            } else {
                assert_eq!(result, Some(4));
                assert_eq!(attempts, [first, second]);
                assert_eq!(out, [192, 0, 2, 99]);
            }
        }
    }

    #[test]
    fn silent_tcp_has_only_the_original_remaining_budget() {
        let tcp = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let mut query = [0; 512];
        let n = dns_build_query(b"catalog.test", 9, &mut query).unwrap();
        let start = Instant::now();
        let left = Duration::from_millis(100);
        assert_eq!(retry(tcp.local_addr().unwrap(), &query[..n], &mut [0; 4], start + left), None);
        assert!(start.elapsed() >= left);
        assert!(start.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn helper_report_uses_fixed_labels_once_per_outcome() {
        let seen = AtomicU8::new(0);
        for (event, expected) in [
            (Event::Answer, c"answer"),
            (Event::Negative, c"negative"),
            (Event::Unavailable, c"unavailable"),
            (Event::TcpRetry, c"TCP retry"),
            (Event::TcpAnswer, c"TCP answer"),
            (Event::TcpNegative, c"TCP negative"),
            (Event::TcpUnavailable, c"TCP unavailable"),
        ] {
            assert_eq!(event.first(&seen), Some(expected));
            assert_eq!(event.first(&seen), None);
        }
    }
}
