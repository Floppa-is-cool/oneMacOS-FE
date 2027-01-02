// SPDX-License-Identifier: MIT
package dev.onemacos.fe;

import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.*;
import java.util.function.Consumer;
import java.util.zip.ZipEntry;
import java.util.zip.ZipFile;

/** Fixed operations only. Nothing from intents, shared storage or command output becomes shell text. */
final class Stage implements AutoCloseable {
    private static final String DIR = "/data/local/tmp/oneios";
    private static final String H = "bin/oneios_root.sh";
    private static final String FE2_LIST = "00109af111ac4eb12cc53ca84d1d1a108ffafab5ff58ce33b3a22bf7e93f40cf";
    private static final String FE3_LIST = "cf3686e02f58d537fc64b19646554b78e5ed33a3575a130d400f228a7fd27d04";
    private static final String FE4_LIST = "8915aaf117b20413276f352acd64aac6164239b4b7b2827cdcd90c7bf1acfe9e";
    private static final String FE5_LIST = "638128d3e961ea0751b0f68fa67cf71cd555486bcb762ba841963e193fd09b04";
    // The early downloads-branch build predated lookup on stripped caches.
    private static final String FE6_PREVIEW_LIST = "94114887242683fea56e4c25d786366c410157ba6f7884c32543b1d76a0176bb";
    private static final String FE6_LIST = "3571f868ee8b448cfee82900e8c9be639f3888bd68a15a77caabdc18a64c22a3";
    private static final String FE7_LIST = "7bfbe4cf405ef28331f50585fb13e43bec582e9b1e0ad1fa24fa66762743438d";
    private static final String FE8_LIST = "cd9a789a72de17af68370b071002280ad3323c668fd21f627ca8f2abecb2e8a1";
    private static final String FE9_LIST = "d1853cafbb7c7625fbbb749795eaab620917184236a48054cf66dfe991687f9d";
    private static final String FE10_LIST = "af7773cd1f2a230da716ddab287c6e7533366c6b7b9b2e01b259cbce8f241460";
    private static final String FE11_LIST = "57693c0e5d297d9663036746ee2c5c20cf8113a9cc7d7404c0c6905bd6dcd49f";
    private static final String FE12_LIST = "b0e8ee0abdd1a71213dc962336d50af15a329b5d602b595560367035bf771eb7";
    private static final String FE13_LIST = "df74a0068c66c008776b70b6b0291cc455341d65534249be7bfa059977162f8d";
    private static final String FE14_LIST = "65e03e2d760dd3736df93648434cf781ffe4398d19cf74c8a02cd158743b4493";
    private static final String FE15_LIST = "5e674f70b1dcd1d440b6141a5ad3f4e0af226cb8cbcbd5cdba9d5ad201e8f250";
    private static final String FE16_LIST = "a37ccb433b260940fd62637e96f35da13a85a29cd0a6954c665d792de5704d3d";
    private static final String FE17_LIST = "91030279134d1388bab3697d011f822f6a23b858a2b9a12a119e0ac5335b9551";
    private static final String FE18_LIST = "278c2a084b2fcbf0aacefabebd627014481edeb8899d9b0d2a6ba407cfae82ba";
    static final String TOUCH_PROMPT = "Slide a bare finger for 4 seconds, then lift. Keep the S Pen away.";
    static final String TOUCH = "FE touch ((before|android|open|ready|resume|summary|after) "
        + "(node=-?[0-9]+ tsp=[0-9,?-]+ pm=(active|suspended|suspending|resuming|unsupported|unknown) live=-?[0-9]+"
        + "( inhibited=[01?] enabled=[01?] irq=-?[0-9]+ chip=(himax|novatek|unknown))?"
        + "|syn=[0-9]+ button=[0-9]+ down=[0-9]+ pos=[0-9]+ drops=[0-9]+ recovered=[0-9]+ misses=[0-9]+ sent=[0-9]+ rejected=[0-9]+ wheel=[0-9]+)"
        + "|handoff (unavailable|mismatch|unconfirmed|busy|adopted)|first slot frame us [0-9]+"
        + "|fallback checks=[0-9]+ held=[0-9]+ frames=[0-9]+ errors=[0-9]+ native=[01]"
        + "|startup reports=[0-9]+|HID (ready|missing|rejected)( us [0-9]+)?)";
    static final String BT = "ikernel: (enter_image pid [0-9]+ /usr/sbin/bluetoothd"
        + "|pid [0-9]+ [(]/usr/sbin/bluetoothd[)] exits, status (0x[0-9a-f]+|[0-9]+)"
        + "|bt: (listening|cannot listen|off|com[.]apple[.]uart[.](sk[.])?bluetooth connected"
        + "|controller left On state|HCI Reset not confirmed|guest client connected(; controller ready)?|HCI open failed|initial HCI Reset failed"
        + "|controller did not become ready|failed to construct HCI controller|guest client disconnected( [(]sent [0-9]+, guest-cmds [0-9]+)?"
        + "|bluetoothd opened com[.]apple[.]uart[.]sk[.]bluetooth channel"
        + "|stage (peer accepted|HAL initialized|open cancelled|serial open|UART lookup|Skywalk lookup|command sent"
        + "|H4 (offered|callout|unavailable)|registry (ready|missing)|probe (device tree|serial|module|controller|transport|address|power) (hit|miss)|wake open"
        + "|serial rate set|(match|property) (IOBluetoothHCIController|IOBluetoothHostController|IOBluetoothHCIControllerUSBTransport|IOBluetoothHostControllerUSBTransport|IOBluetoothHostControllerTransport|IOBluetoothHostControllerUARTTransport|IOSerialBSDClient|transport-encoding|transport-speed) (hit|miss)"
        + "|guest reset complete|version read|LE scan requested|LE advertisement|LE connected|Classic inquiry requested"
        + "|Classic inquiry result|Classic connected|Classic SSP complete|encrypted|disconnected|command threshold|transport error [0-9]+)))";
    private static final String WIFI = "ikernel: (FE Wi-Fi: ((connect|probe) failed errno [0-9]+|peer rejected|handoff failed|invalid request|no join requested|join queued|guest start (with|without) lease|session retained on guest leave|join unavailable|control unavailable"
        + "|carrier recheck|reconnect (attempt [0-9]+|retry in [36]s|unavailable|limit)"
        + "|link ipv4=[01] gateway=[01] default=[01] nameservers=[0-9]+ elapsed_s=[0-9]+)"
        + "|wifi: guest leave req=(22|29) bytes=[0-9]+|wifi control: power [01]|net uplink: refusing malformed table208 command"
        + "|net uplink: (published )?primary=(none|wifi|cellular|wlan[0-9]+|rmnet_data[0-9]+)( nameservers=[0-9]+)?"
        + "|wifi control: (join done: associated|DHCP acquisition failed|DHCP lease( refused| [0-9]+s(, renew [0-9]+s, rebind [0-9]+s)?)|leave|supplicant died|link down( [(](reason [0-9]+|no carrier)[)])?|join failed(: status [0-9]+ code [0-9]+)?|join could not start(: errno [0-9]+)?|join: no result in [0-9]+ s))";
    // Restrict matches to process lifecycle and fixed DNS results. Skip request URLs, account
    // fields, search strings and any free-form service output.
    private static final String STORE_PROCESS = "(/System/Applications/App Store[.]app/Contents/MacOS/App Store"
        + "|/(System/Library/[A-Za-z0-9_./-]+/|usr/libexec/)(commerce|appstoreagent|storekitagent|appstorecomponentsd|nsurlsessiond|idroid-dns))";
    private static final String STORE = "ikernel: (enter_image pid [0-9]+ " + STORE_PROCESS
        + "|Mac DNS: (answer|negative|unavailable|TCP retry|TCP answer|TCP negative|TCP unavailable)"
        + "|pid [0-9]+ [(]" + STORE_PROCESS + "[)] exits, status (0x[0-9a-f]+|[0-9]+)"
        + "|guest (fault|breakpoint [(]brk[)]) [(]" + STORE_PROCESS + " pid [0-9]+[)]: signal [0-9]+)";
    private static final String INPUT = TOUCH + "|ikernel: (input: first (touch frame from /dev/input/event[0-9]+ sent to guest( us [0-9]+)?|contact detected on /dev/input/event[0-9]+( via slot query)?)"
        + "|input: touchscreen reconnected on /dev/input/event[0-9]+|input: released silent touchscreen on (wake|guest ready)"
        + "|input /dev/input/event[0-9]+ is gone|pen: first pointer frame sent to guest"
        + "|side key: (lock shortcut (sent|unavailable)|brightness [0-9]+%))";
    private static final String GPU_BATCH = "ikernel: FE GPU: (inline fallback|shared batches=[0-9]+ last_bytes=[0-9]+)";
    private static final String MOTION = "ikernel: FE motion (drag|scroll) (swap|kms|swap-to-kms|swap-to-rx|rx-to-kms)"
        + " n=[0-9]+ total=[0-9]+ sum_us=[0-9]+ us p50=[0-9]+ p95=[0-9]+ p99=[0-9]+ max=[0-9]+( fps_x100=[0-9]+)?";
    private static final String LAUNCH = "ikernel: (FE launch pid [0-9]+ setup_us=-?[0-9]+ cpu_us=-?[0-9]+ hint=(restored|skipped|changed|failed)"
        + "|jetsam: batch recovered after [0-9]+, available [0-9]+ kB"
        + "|guest reboot requested by pid 1, flags (0x[0-9a-f]+|0): ending guest session)";
    private static final String LOAD = "ikernel: FE load us=[0-9]+ input=(drag|scroll|other) cpu_permille=-?[0-9]+"
        + " used_mib=-?[0-9]+ case_dc=-?[0-9]+ cell_dc=-?[0-9]+ soc_dc=-?[0-9]+";
    private static final String ROOT =
        "set -eu\numask 077\n[ \"$(id -u)\" = 0 ] || { echo 'Temporary root required'; exit 2; }\n"
        + "[ \"$(getprop ro.product.model):$(getprop ro.product.device)\" = SM-X520:gts10fewifi ] || exit 2\n"
        + "case \"$(getprop ro.soc.model | tr '[:upper:]' '[:lower:]')\" in "
        + "s5e8855|exynos1580|'exynos 1580') ;; *) exit 2 ;; esac\n"
        + "s=" + DIR + "\n";
    private static final String ENTER =
        "[ ! -L \"$s\" ] && cd \"$s\" && [ \"$(stat -c %u:%a .)\" = 0:700 ] || exit 2\n"
        + "[ ! -L bin ] && [ ! -L config ] || exit 2\n";
    private static final String IDLE =
        "if pidof xnuhost ikernel >/dev/null; then echo 'Session active'; exit 2; fi\n"
        + "if [ -f control/boot ] && [ \"$(cat control/boot)\" = \"$(cat /proc/sys/kernel/random/boot_id)\" "
        + "]; then\n"
        + " case \"$(cat control/state)\" in starting|running|returning) echo 'Session active'; exit 2;; "
        + "esac\nfi\n";
    private final String list, owner, version;
    private final boolean rollback;
    private static String verify(String file, String hash) {
        return "[ -f " + file + " ] && [ ! -L " + file + " ] || exit 2\n"
            + "echo '" + hash + "  " + file + "' | sha256sum -c -\n";
    }
    private final ZipFile zip;
    private final Consumer<String> report;
    private final String helper, paired;
    private final Map<String, String> setup, files;

    Stage(String apk, boolean rollback, Consumer<String> report) throws IOException {
        this.rollback = rollback;
        list = rollback ? FE7_LIST : Pins.LIST;
        version = rollback ? "0.1.125-fe7" : "0.1.125-fe19";
        owner = "[ ! -L .fe-owner ] && [ \"$(cat .fe-owner)\" = " + list
            + " ] || { echo 'Existing OneiOS stage left untouched'; exit 2; }\n";
        this.report = report;
        zip = new ZipFile(apk);
        setup = sums("setup.sha256");
        files = sums("runtime.sha256");
        helper = verify(H, Objects.requireNonNull(setup.get("oneios_root.sh")));
        paired = ROOT + ENTER + owner + helper + verify("runtime.sha256", list)
            + verify("oneios_switch.sh", Pins.SWITCH)
            + verify("oneios_return.sh", Objects.requireNonNull(files.get("scripts/oneios_return.sh")))
            + "cmp config/xnuhost.conf runtime/lib/x520.conf\n";
    }
    public void close() throws IOException {
        zip.close();
    }
    private ZipEntry entry(String path) throws IOException {
        // Never fall back to a trial binary for a missing rollback file.
        boolean old = rollback && (path.equals("runtime.sha256") || path.equals("runtime/runtime.json")
            || path.equals("runtime/bin/xnuhost") || path.equals("runtime/bin/oneios-tool")
            || path.equals("runtime/bin/ikernel") || path.equals("runtime/bin/ikernel-gpuhost")
            || path.equals("runtime/lib/x520.conf") || path.equals("runtime/NOTICE"));
        ZipEntry e = zip.getEntry((old ? "assets/fe7/" : "assets/fe/") + path);
        if (e == null || e.isDirectory() || e.getSize() < 0)
            throw new IOException("Missing asset " + path);
        return e;
    }
    private List<String> lines(String name) throws IOException {
        List<String> result = new ArrayList<>();
        try (BufferedReader r = new BufferedReader(
                 new InputStreamReader(zip.getInputStream(entry(name)), StandardCharsets.UTF_8))) {
            for (String line; (line = r.readLine()) != null;) result.add(line);
        }
        return result;
    }
    private Map<String, String> sums(String name) throws IOException {
        Map<String, String> map = new LinkedHashMap<>();
        for (String line : lines(name)) {
            if (!line.matches("[0-9a-f]{64}  [A-Za-z0-9_][A-Za-z0-9._+/\\-]*") || line.contains("..")
                || map.put(line.substring(66), line.substring(0, 64)) != null)
                throw new IOException("Invalid asset list");
        }
        return map;
    }

    // Drain stdout while streaming the signed APK assets to the helper's exact-length reads.
    private String run(String script, List<String> payload, String expected) throws Exception {
        Process child = new ProcessBuilder("su", "-c", script).redirectErrorStream(true).start();
        StringBuilder tail = new StringBuilder();
        java.util.concurrent.FutureTask<Void> reader = new java.util.concurrent.FutureTask<>(() -> {
            try (BufferedReader r = new BufferedReader(new InputStreamReader(child.getInputStream()))) {
                for (String line; (line = r.readLine()) != null;) {
                    if (line.length() > 4096)
                        line = line.substring(0, 4096);
                    tail.append(line).append('\n');
                    if (tail.length() > 65536)
                        tail.delete(0, 32768);
                    if (!line.endsWith(": OK"))
                        report.accept(line);
                }
            }
            return null;
        });
        new Thread(reader, "FE-report").start();
        try {
            IOException failed = null;
            try (OutputStream out = new BufferedOutputStream(child.getOutputStream(), 131072)) {
                byte[] buf = new byte[131072];
                for (String path : payload) {
                    try (InputStream in = zip.getInputStream(entry(path))) {
                        for (int n; (n = in.read(buf)) != -1;) out.write(buf, 0, n);
                    }
                }
            } catch (IOException e) {
                failed = e;
            }
            int rc = child.waitFor();
            reader.get();
            if (rc != 0 || !tail.toString().endsWith(expected + "\n"))
                throw new IOException(failureMessage(tail.toString(), rc));
            if (failed != null)
                throw failed;
            return tail.toString();
        } finally {
            if (child.isAlive())
                child.destroyForcibly();
        }
    }
    static String failureMessage(String tail, int rc) {
        for (String line : tail.split("\n")) {
            if (line.startsWith("PREFLIGHT REFUSED: battery at ") && line.endsWith("% and not charging"))
                return "Plug in the charger or charge to 30%, then run full preflight again.";
            if (line.startsWith("PREFLIGHT REFUSED: "))
                return "Preflight stopped. " + line.substring("PREFLIGHT REFUSED: ".length());
            if (line.equals("Temporary root required"))
                return "Grant OneMacOS FE root access and try again.";
        }
        return "Setup stopped (" + rc + "). Open Device report for details.";
    }
    private String run(String script, String expected) throws Exception {
        return run(script, Collections.emptyList(), expected);
    }
    // FE 2 through FE 7 used the same root helper and switch. Verify before changing either marker.
    // The existing installer replaces runtime/ only. Never remove the guest or scratch directory.
    private String upgrade(String priorList) {
        if (priorList.equals(list)) return "";
        boolean storefront = priorList.equals(Pins.LIST) || priorList.equals(FE15_LIST)
                || priorList.equals(FE16_LIST) || priorList.equals(FE17_LIST) || priorList.equals(FE18_LIST);
        String undoJobs = rollback && (storefront || priorList.equals(FE11_LIST) || priorList.equals(FE12_LIST)
                || priorList.equals(FE13_LIST) || priorList.equals(FE14_LIST))
            ? "[ ! -L runtime/bin ] && [ ! -L runtime/bin/oneios-tool ] && [ ! -L ikernel-macos-root ] || exit 2\n"
                + "if [ -f ikernel-macos-root/sbin/launchd ]; then\n"
                + (storefront ? " ./runtime/bin/oneios-tool fwprep fe-mac-jobs ikernel-macos-root --disable-storefront\n" : "")
                + " ./runtime/bin/oneios-tool fwprep fe-mac-jobs ikernel-macos-root --disable-bluetooth\nfi\n"
            : "";
        return "if [ -f .fe-owner ] && [ ! -L .fe-owner ] && [ \"$(cat .fe-owner)\" = " + priorList
            + " ]; then\n"
            + ("if pidof oneios-tool >/dev/null; then echo 'Finish preparation before updating'; exit 2; "
               + "fi\n")
            + helper + verify("runtime.sha256", priorList) + verify("oneios_switch.sh", Pins.SWITCH)
            + "[ ! -L runtime ] && [ ! -L config/xnuhost.conf ] && [ ! -L .fe-installed ] || exit 2\n"
            + ("(cd runtime && sha256sum -c ../runtime.sha256)\ncmp config/xnuhost.conf "
               + "runtime/lib/x520.conf\n")
            + undoJobs + "echo 'Updating FE runtime'\n[ ! -L .fe-owner.next ]\necho " + list
            + " > .fe-owner.next\n"
            + "if [ -f .fe-installed ]; then mv -f .fe-installed .fe-previous; fi\n"
            + "mv -f .fe-owner.next .fe-owner\nfi\n";
    }
    void install() throws Exception {
        String fresh = "if [ ! -e \"$s\" ] && [ ! -L \"$s\" ]; then\n"
                + " if pidof xnuhost ikernel >/dev/null; then exit 2; fi\n"
                + " mkdir -m 700 \"$s\"\n" + ENTER + " echo " + list + " > .fe-owner\nfi\n";
        String migrate = (rollback ? upgrade(Pins.LIST)
                : upgrade(FE2_LIST) + upgrade(FE3_LIST) + upgrade(FE4_LIST) + upgrade(FE5_LIST)
                + upgrade(FE6_PREVIEW_LIST) + upgrade(FE6_LIST) + upgrade(FE7_LIST))
                + upgrade(FE8_LIST) + upgrade(FE9_LIST) + upgrade(FE10_LIST) + upgrade(FE11_LIST)
                + upgrade(FE12_LIST) + upgrade(FE13_LIST) + upgrade(FE14_LIST) + upgrade(FE15_LIST)
                + upgrade(FE16_LIST) + upgrade(FE17_LIST) + upgrade(FE18_LIST);
        String status = run(ROOT + (rollback ? "" : fresh) + ENTER + IDLE + migrate + owner
                + "if [ -e .fe-installed ]; then echo '@@INSTALLED'; fi\necho '@@STAGE'",
            "@@STAGE");
        if (status.contains("@@INSTALLED\n")) {
            run(paired + "echo '@@VERIFIED'", "@@VERIFIED");
            return;
        }
        run(ROOT + ENTER + owner + IDLE + "mkdir -p bin config\n[ ! -L bin/helper.tmp ]\ncat > bin/helper.tmp\n"
                + verify("bin/helper.tmp", setup.get("oneios_root.sh"))
                + "chmod 700 bin/helper.tmp\nmv -f bin/helper.tmp " + H + "\necho '@@HELPER'",
            Collections.singletonList("oneios_root.sh"), "@@HELPER");
        List<String> payload = new ArrayList<>();
        StringBuilder cmd = new StringBuilder(ROOT + ENTER + owner + IDLE + helper);
        for (String p : Arrays.asList("boot_status.sh", "OneOSBootStatus.dex", "oneos_boot_icon.png")) {
            cmd.append("sh " + H + " script " + p + " " + entry(p).getSize() + " " + setup.get(p) + "\n");
            payload.add(p);
        }
        cmd.append("sh " + H + " begin runtime </dev/null\n");
        List<String> executable = lines("executable");
        for (Map.Entry<String, String> row : files.entrySet()) {
            String p = row.getKey(), path = "runtime/" + p;
            cmd.append("sh " + H + " receive runtime " + p + " " + entry(path).getSize() + " "
                + row.getValue() + (executable.contains(p) ? " 0755\n" : " 0644\n"));
            payload.add(path);
        }
        cmd.append("sh " + H + " finish runtime " + files.size()
            + " " + version + " 1 bin/xnuhost 1 0 none none none </dev/null\n"
            + verify("runtime.sha256", list) + verify("oneios_switch.sh", Pins.SWITCH)
            + "cp runtime/lib/x520.conf config/xnuhost.conf\nchmod 600 config/xnuhost.conf\n"
            + "touch .fe-installed\necho '@@RUNTIME'");
        run(cmd.toString(), payload, "@@RUNTIME");
    }
    boolean probe() throws Exception {
        run(paired + IDLE + "sh ./oneios_switch.sh --fe-preflight", "FE PREFLIGHT OK");
        return run(
            paired + "if [ -f ikernel-macos-root/sbin/launchd ]; then echo '@@ROOT'; fi\necho '@@DONE'",
            "@@DONE")
            .contains("@@ROOT\n");
    }
    void prepare() throws Exception {
        run(paired + IDLE + "sh ./oneios_switch.sh --fe-preflight\nsh " + H + " prepare-macos",
            "@@OK prepare-macos");
    }
    void check() throws Exception {
        run(paired + IDLE + "[ ! -L runtime ] && [ ! -L runtime/bin ] && [ ! -L ikernel-macos-root ] || exit 2\n"
            + verify("runtime/bin/oneios-tool", Objects.requireNonNull(files.get("bin/oneios-tool")))
            + "./runtime/bin/oneios-tool fwprep fe-mac-jobs ikernel-macos-root\n"
            + "./runtime/bin/oneios-tool fwprep fe-mac-jobs ikernel-macos-root --storefront\necho @@JOBS", "@@JOBS");
        String result = run(paired + IDLE + "sh ./oneios_switch.sh --check", "PREFLIGHT OK");
        if (!result.contains("FE Vulkan probe OK\n") || !result.contains("Hardware Metal preflight: ok")
            || !result.contains("iKernel macOS root ready") || !result.contains("takeover=untested"))
            throw new IOException("Incomplete hardware or macOS evidence");
    }
    void switchAfterConfirmation(long versionCode, byte[] request) throws Exception {
        try {
            sampleAndSwitch(versionCode, request);
        } finally {
            java.util.Arrays.fill(request, (byte)0);
        }
    }
    private String checkedInput() {
        return verify("runtime/bin/xnuhost", Objects.requireNonNull(files.get("bin/xnuhost")));
    }
    private void sampleAndSwitch(long versionCode, byte[] request) throws Exception {
        String checked = paired + IDLE + "[ ! -L runtime ] && [ ! -L runtime/bin ] || exit 2\n"
            + verify("runtime/bin/oneios-tool", Objects.requireNonNull(files.get("bin/oneios-tool")));
        // The helper must already hold its evdev queue during this Android
        // gesture. Only the aggregate baseline is written to the private stage.
        String sample = checked + checkedInput()
            + "[ ! -L .fe19-touch ] && [ ! -d .fe19-touch ] || exit 2\n"
            + "tmp=$(mktemp .fe19-touch.XXXXXX)\ntrap 'rm -f \"$tmp\"' EXIT\n"
            + "echo '" + TOUCH_PROMPT + "'\n./runtime/bin/xnuhost --fe-touch-sample > \"$tmp\"\n"
            + "mv -f \"$tmp\" .fe19-touch\ntrap - EXIT\necho @@TOUCH";
        // The helper holds the touchscreen open until the native reader starts.
        // Its only credential input is stdin. The socket holds no data on disk.
        String serve = checked + "if [ -S .fe-wifi-once ] && [ ! -L .fe-wifi-once ]; then unlink .fe-wifi-once; fi\n"
            // The verified helper starts a separate session before the switch.
            + "trap '' HUP\n"
            + "if [ -w /sys/fs/cgroup/cgroup.procs ]; then echo $$ > /sys/fs/cgroup/cgroup.procs || echo 'Cannot isolate session helper'; fi\n"
            + "exec ./runtime/bin/oneios-tool fwprep fe-wifi-once\n";
        Process relay = new ProcessBuilder("su", "-c", serve).redirectErrorStream(true).start();
        try {
            try (OutputStream out = relay.getOutputStream()) {
                out.write(request);
            } finally {
                java.util.Arrays.fill(request, (byte)0);
            }
            BufferedReader stream = new BufferedReader(new InputStreamReader(relay.getInputStream()));
            String line;
            do {
                line = stream.readLine();
                if (line == null) throw new IOException("Session handoff failed before switching");
            } while (!line.equals("@@JOIN-READY touch held") && !line.equals("@@JOIN-READY touch unavailable"));
            if (!relay.waitFor(10, java.util.concurrent.TimeUnit.SECONDS) || relay.exitValue() != 0)
                throw new IOException("Session helper did not detach. One UI is still active.");
            report.accept(line.endsWith("touch held") ? "Touchscreen held open" : "Touchscreen hold unavailable");
            run(sample, "@@TOUCH");
            run(paired + IDLE + "sh " + H + " switch " + versionCode + " 1 takeover ikernel-metal", "@@OK switch");
        } catch (Exception ex) {
            relay.destroy();
            throw ex;
        }
    }
    // Keep early negotiation and late losses independently for each device. A
    // shell read consumes exactly one line at a time from the pipe before tail.
    static String events() {
        return " events() { echo \"$1 (first and last 32)\"; LC_ALL=C tr -d '\\000' < \"$f\""
            + " | LC_ALL=C grep -oE \"$2\" | { n=0; while [ \"$n\" -lt 32 ] && IFS= read -r line; do"
            + " printf '%s\\n' \"$line\"; n=$((n+1)); done; tail -n 32; }; }\n"
            + " events 'Wi-Fi and IP configuration' '" + WIFI + "'\n"
            + " events 'Bluetooth daemon and HCI' '" + BT + "'\n"
            + " events 'Finger touch and pen' '" + INPUT + "'\n"
            + " events 'App Store and system services' '" + STORE + "'\n"
            + " events 'Finger motion timing' '" + MOTION + "'\n"
            + " events 'GPU command batches' '" + GPU_BATCH + "'\n"
            + " events 'Launch, memory recovery and shutdown' '" + LAUNCH + "'\n"
            + " events 'CPU, RAM and temperatures' '" + LOAD + "'\n"
            + " events 'Thermal protection' 'thermal: (BATTERY SAFEGUARD|off [(]no readable thermal sensors[)]"
            + "|[a-z]+( [(]by [a-zA-Z ]+[)])?: case [-0-9.C ]+, SoC [-0-9.C ]+ [(][a-zA-Z0-9_.-]+[)], battery (-|-?[0-9]+[.][0-9] C))'\n";
    }
    void logs() throws Exception {
        // The latest host log stays in session/ until the next switch. Keep startup and
        // recent failures separately so frame timing messages cannot bury launch evidence.
        // The guest cache is mapped at the recorded addresses. Use the paired tool
        // in read-only mode. Only bounded hex values go to stdin, never to the shell.
        run(paired + IDLE + "[ ! -L runtime ] && [ ! -L runtime/bin ] || exit 2\n"
                + verify("runtime/bin/oneios-tool", Objects.requireNonNull(files.get("bin/oneios-tool")))
                + "[ ! -L session ] || exit 2\nfor f in switch.log return.log; do\n"
                + (" if [ -f \"$f\" ] && [ ! -L \"$f\" ]; then echo \"$f\"; tail -n 40 \"$f\"; "
                    + "fi\ndone\n")
                + "if [ ! -L ikernel-macos-root ] && [ -f ikernel-macos-root/sbin/launchd ]; then\n"
                + " ./runtime/bin/oneios-tool fwprep fe-mac-jobs ikernel-macos-root --bluetooth-status 2>/dev/null"
                + " || echo 'Bluetooth job status unavailable'\n"
                + " ./runtime/bin/oneios-tool fwprep fe-mac-jobs ikernel-macos-root --storefront-status 2>/dev/null"
                + " || echo 'Storefront status unavailable'\nfi\n"
                + "echo 'Android at report time'\ngetenforce || true\n"
                + checkedInput()
                + "./runtime/bin/xnuhost --fe-touch-state | LC_ALL=C grep -oE '" + TOUCH + "' | head -n 1\n"
                + "if [ -f .fe19-touch ] && [ ! -L .fe19-touch ]; then echo 'Last switch attempt in One UI'; "
                + "LC_ALL=C grep -oE '" + TOUCH + "' .fe19-touch | head -n 2; fi\n"
                + "f=session/xnuhost.log\nif [ -f \"$f\" ] && [ ! -L \"$f\" ]; then\n"
                + " echo 'Guest display at startup'\n"
                + " head -c 4194304 \"$f\" | LC_ALL=C tr -d '\\000' | LC_ALL=C grep -oE 'RB_DISABLE_GPU=[01]' | head -n 1\n"
                + " head -c 4194304 \"$f\" | LC_ALL=C tr -d '\\000' | LC_ALL=C grep -E "
                + "'ikernel: (guest OS macOS, desktop|scanout: (.*framebuffers as wide as their pitch"
                + "|imported buffer|cannot import buffer|first flip committed))' | head -n 5 | cut -c1-320\n"
                + " echo 'Input and memory policy'\n"
                + " head -c 4194304 \"$f\" | LC_ALL=C tr -d '\\000' | LC_ALL=C grep -E "
                + "'oneios inner: cgroup .*memory.swap|ikernel: (input .+ touch|input: (no touchscreen|touch rotate)"
                + "|pen: (/dev/input|off))|brightness: (touch|pen):' | head -n 10 | cut -c1-320\n"
                + " recent() { tail -c 16777216 \"$f\" | LC_ALL=C tr -d '\\000'; }\n"
                + " early() { head -c 16777216 \"$f\" | LC_ALL=C tr -d '\\000'; }\n"
                + " echo 'Desktop starts'\n"
                + " recent | LC_ALL=C grep -E 'ikernel: (enter_image|posix_spawn) .*/(Finder|Dock|WindowServer"
                + "|MenuBarAgent|WallpaperAgent|SystemUIServer|Wallpaper|WallpaperImageExtension|lsd)( |$)'"
                + " | tail -n 8 | cut -c1-240\n"
                + " echo 'Application starts'\n"
                + " recent | LC_ALL=C grep -E 'ikernel: (enter_image|posix_spawn) .*/"
                + "(TextEdit|Calculator|Safari|System Settings|Terminal|Preview)( |$)' | tail -n 10 | cut -c1-240\n"
                + " echo 'Hardware and performance'\n"
                + " hardware() { LC_ALL=C grep -oE 'HAL (AIDL|1[.][01])|bluetooth: the AIDL HAL( refused initialize| called back)?|ikernel: (Mac direct file lookup enabled"
                + "|enter_image pid [0-9]+ /[A-Za-z0-9_./ -]+/(airportd|WiFiAgent|powerd|bluetoothd)$"
                + "|battery link: (connected, [0-9]+%( charging)?|no initial reading|a write failed)"
                + "|battery: the bridge did not open|wifi control: (listening|cannot listen|scan done: [0-9]+ networks|power [01](: errno [0-9]+)?)"
                + "|wifi: unhandled APPLE80211 req=[0-9]+ set=[01]"
                + "|input: power key (down|up)|side key: backlight (on|off))'; }\n"
                + " { early | hardware | head -n 18; recent | hardware | tail -n 12; } | uniq\n"
                + events()
                + " echo 'Recent frame timings in order'\n"
                + " recent | LC_ALL=C grep -oE '(peak gap ended us [0-9]+, )?GPU presents [0-9]+ attempted [0-9]+ ok [0-9]+ failed, IDFB [0-9]+ publications, [0-9]+ coalesced, queue [0-9]+ max-us, present [0-9]+ max-us, SwapBegin [0-9]+ paced [0-9]+ timed out, SwapEnd [0-9]+ >12[.]5ms, [0-9]+ max-us"
                + "|WindowServer: [0-9]+ completions over a [0-9.]+ s window, the GPU ran [0-9.]+ ms, placed samples seen this long after the GPU ended it: p50 [0-9]+ ms, p95 [0-9]+ ms, p99 [0-9]+ ms, max [0-9]+ ms, mean [0-9]+ ms(; [0-9]+ placements rejected, window ended us [0-9]+)?"
                + "|the scanout: KMS us [0-9]+( [+][0-9,]+)?"
                + "|the scanout: [0-9]+ frames to the panel in [0-9.]+ s [(][0-9A-Za-z, ]+[)]( commits: [0-9A-Za-z, .>-]+ unshown)?' | tail -n 24\n"
                + " echo 'Menu bar services'\n"
                + " menu() { LC_ALL=C grep -E 'ikernel: (enter_image pid [0-9]+ .*/(MenuBarAgent|SystemUIServer)$|pid [0-9]+ .*/(MenuBarAgent|SystemUIServer)[)] exits, status)' | cut -c1-300; }\n"
                + " { early | menu | head -n 6; recent | menu | tail -n 6; } | LC_ALL=C sort -u\n"
                + " echo 'Nonzero exit callers'\n"
                + " callers() { LC_ALL=C grep -E 'ikernel: exit[(]-?[0-9]+[)] pid [0-9]+ /System/.*[/](Finder|TextEdit|Calculator|Safari|System Settings|Terminal|Preview|MenuBarAgent|SystemUIServer|WallpaperAgent|NotificationCenter) [[]' | cut -c1-512; }\n"
                + " firstcallers() { { early; recent; } | callers | LC_ALL=C grep -E \"$1\" | head -n \"$2\"; }\n"
                + " selected=$( { firstcallers '/System/Applications/' 6; firstcallers '/(MenuBarAgent|SystemUIServer) ' 2;"
                + " firstcallers '/(Finder|WallpaperAgent|NotificationCenter) ' 3; } | LC_ALL=C sort -u )\n"
                + " printf '%s\\n' \"$selected\"\n"
                + " echo 'First named faults'\n"
                + " early | LC_ALL=C grep -E 'ikernel: (guest .*pid [0-9]+.*signal [0-9]|host fault|fatal:|os_fault_with_payload)"
                + "|VK_ERROR_|device lost|GPU fault' | head -n 8 | cut -c1-320\n"
                + " echo 'Guest faults and memory pressure'\n"
                + " recent | LC_ALL=C grep -E 'ikernel: (jetsam:|out of memory|fatal:|guest .*signal [0-9]"
                + "|host fault|os_fault_with_payload)|VK_ERROR_|device lost|GPU fault' | tail -n 10 | cut -c1-240\n"
                + " echo 'App exits and faults'\n"
                + " recent | LC_ALL=C grep -E 'ikernel: (pid [0-9]+ .*exits, status|guest .*pid [0-9]+.*signal [0-9])' | LC_ALL=C grep -E '/(Finder|TextEdit|Calculator|Safari|System Settings|Terminal|Preview)( |[)])' | tail -n 10 | cut -c1-320\n"
                + " echo 'Desktop exits'\n"
                + " recent | LC_ALL=C grep -E 'ikernel: pid [0-9]+ .*/(WallpaperAgent|MenuBarAgent|ControlCenter|filecoordinationd)[)] exits, status' | tail -n 8 | cut -c1-300\n"
                + " echo 'Guest fault locations'\n"
                + " faults() { LC_ALL=C grep -E 'ikernel: guest .*pid [0-9]+.*signal [0-9]' | cut -c1-480; }\n"
                + " focus() { faults | LC_ALL=C grep -E '/(Finder|TextEdit|Calculator|Safari|System Settings|Terminal|Preview|WallpaperAgent|MenuBarAgent|ControlCenter|filecoordinationd) pid '; }\n"
                + " { early | focus | head -n 8; recent | focus | tail -n 8; } | LC_ALL=C sort -u | cut -c1-320\n"
                + " addresses() { LC_ALL=C grep -oE '(pc|lr) 0x[0-9a-fA-F]{8,16}([ ]|$)' | cut -d' ' -f2; }\n"
                + " echo 'Storage and desktop services'\n"
                + " { early | LC_ALL=C grep -E 'ikernel: (enter_image|jetsam:|pid |guest ).*/(diskarbitrationd|chronod|launchservicesd|filecoordinationd|opendirectoryd|secinitd)( |[)]|$)' | head -n 12; recent | LC_ALL=C grep -E 'ikernel: jetsam:' | tail -n 6; } | cut -c1-300\n"
                + " echo 'Selected fault frames'\n"
                + " traces() { LC_ALL=C grep -E -A 14 'ikernel: guest .*/(Finder|TextEdit|Calculator|Safari|System Settings|Terminal|Preview|WallpaperAgent|MenuBarAgent|ControlCenter|filecoordinationd|diskarbitrationd|chronod) pid [0-9]+.*signal [0-9]' | LC_ALL=C grep -E 'ikernel: (guest .*pid [0-9]+.*signal [0-9]| +frame +[0-9]+ 0x[0-9a-fA-F]+)' | cut -c1-320; }\n"
                + " stack=$( { early | traces | head -n 24; recent | traces | tail -n 24; } )\n"
                + " printf '%s\\n' \"$stack\"\n"
                + " addrs=$( { printf '%s\\n' \"$selected\" | LC_ALL=C grep -oE '0x[0-9a-fA-F]{8,16}' | LC_ALL=C sort -u | head -n 32;"
                + " early | focus | addresses | head -n 16; recent | focus | addresses | tail -n 16; printf '%s\\n' \"$stack\" | LC_ALL=C grep -oE 'frame +[0-9]+ 0x[0-9a-fA-F]{8,16}' | LC_ALL=C grep -oE '0x[0-9a-fA-F]+'; early | faults | addresses | head -n 12; } | LC_ALL=C sort -u | head -n 64 )\n"
                + " if [ -n \"$addrs\" ]; then\n"
                + "  root=\"$PWD/ikernel-macos-root\"\n"
                + "  cache=\n"
                + "  for rel in System/Cryptexes/OS/System/Library/Caches/com.apple.dyld System/Cryptexes/OS/System/Library/dyld System/Volumes/Preboot/Cryptexes/OS/System/Library/dyld System/Library/Caches/com.apple.dyld; do\n"
                + "   dir=$(readlink -f \"$root/$rel\" 2>/dev/null) || continue\n"
                + "   case \"$dir\" in \"$root\"/*) ;; *) continue;; esac\n"
                + "   if [ -f \"$dir/dyld_shared_cache_arm64e\" ] && [ ! -L \"$dir/dyld_shared_cache_arm64e\" ]; then cache=\"$dir\"; break; fi\n"
                + "  done\n"
                + "  echo 'Shared cache symbols'\n"
                + "  if [ -n \"$cache\" ] && [ ! -L \"$root\" ]; then\n"
                + "   printf '%s\\n' \"$addrs\" | runtime/bin/oneios-tool sym --no-index --dsc \"$cache\" --slide 0 --stdin 2>&1 | head -n 66 | cut -c1-240\n"
                + "  else echo 'Guest cache unavailable'; fi\n"
                + " fi\n"
                + "fi\necho '@@LOGS'",
            "@@LOGS");
    }
    void removeAfterConfirmation() throws Exception {
        run(paired + IDLE + "cd / && sh " + DIR + "/" + H + " remove", "@@OK remove");
    }
}
