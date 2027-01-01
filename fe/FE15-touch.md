# FE15 finger input on the Galaxy Tab S10 FE Wi-Fi

**Experimental, unbooted on SM-X520.** The FE14 Android 17 report for X520XXUBDZJA establishes where finger evidence disappeared. Before the switch, event10 recorded 208 SYN reports, one finger down and 395 position changes. The same Samsung protocol B touchscreen opened in the native session. No SYN report, tracking edge or motion reached the reader in nearly eleven minutes, including after both reopens. The S Pen produced the first pointer frame. A ready HID queue therefore cannot establish finger input. The Samsung enabled value stayed at 1 and runtime power management reported unsupported. Neither reading proves controller activity.

## What changed

The FE14 helper kept a file open across Android shutdown but the native reader used a different queue. FE15 starts the helper before the four-second gesture and passes the open descriptor over the existing local session socket. The host checks both descriptors against the same Samsung character device, requires queued contact evidence and discards all sample events. It only adopts an idle reader. The original Wi-Fi request bytes and the offline option work without a descriptor.

The [tablet source for Samsung's enabled flag](https://github.com/Flopster101/kernel_device_samsung_gts10fewifi/blob/a2e9c6956abfcd695aa78e74601e1ed59430cdca/device/mx/mx8855/drivers/input/sec_input/sec_cmd.c#L864-L940) uses a software flag. A display-on request can be ignored while this flag is already set. This reference does not identify the exact driver in X520XXUBDZJA. The report therefore compares kernel state, interrupts and actual input without attempting a power sequence from another model.

FE15 keeps the tablet reader open at the first guest frame. A manual Side wake may refresh a never-active reader only when its queue and slots are idle. A removed device can still reconnect. No part of this input change writes touch power settings, grabs input or changes pen and volume-key routing.

FE14 could only use live kernel slots to recover a missing tracking edge after receiving a frame. A completely silent queue never triggered recovery. On the FE direct pointer, FE15 waits for guest readiness, a connected panel and an interactive display. It samples just the protocol B tracking IDs once per 32 ms while idle. Only after observing empty slots may it follow a new live contact. It then samples at 12 ms intervals, checks the identity of each slot before and after the position reads and uses the ordinary rotation, drag, scroll and lift handling. Queued packets take priority. Actual finger events hand control back to the event reader. Three failed queries stop sampling for that reader.

The fallback can miss a very short tap. It cannot recover an inactive controller or supply a press when Linux itself has no contacts. It never uses the pen as evidence of a finger.

## Physical checks for Mayo

1. Keep the S Pen away from the screen while testing fingers. Verify tap and drag in Android and slide a bare finger during the prompted sample. Lift before One UI exits.
2. With the Mac desktop visible, test a one-second finger press, drag and lift on a safe Finder target first. Then test short taps, all four corners and two-finger scrolling. Check for duplicate clicks or stuck buttons. Test the pen and external mouse separately.
3. If touch is still silent, try one manual Side off/on cycle and repeat the press. Return using both volume keys for three seconds. Confirm Android touch again. Stop further testing if Android touch fails.
4. Read the report before the next switch. Compare the Android counts, native summary, fallback and HID lines. Record which gestures worked visibly.

| Report field | What it establishes |
| --- | --- |
| handoff | An adopted descriptor saw Android motion, matched the Samsung panel and was idle at the switch. Unavailable, mismatch, unconfirmed or busy keeps the normal reader. Check this separately from any new finger activity on the desktop. |
| inhibited, enabled | Read-only Linux input flags, separate from the Samsung tsp value. A question mark means unavailable. |
| irq | Total across CPUs only when this input's parent names a readable IRQ. Compare changes during deliberate movement. A shared IRQ can also count unrelated activity. A value of -1 means unavailable. |
| chip | Exact device-tree compatible match on the input parent. A missing or ambiguous match is unknown. The [tablet device tree](https://github.com/Flopster101/kernel_device_samsung_gts10fewifi/tree/a2e9c6956abfcd695aa78e74601e1ed59430cdca/device/mx/mx8855/arch/arm64/boot/dts/samsung) includes Himax and Novatek variants. The reader uses neither name to select power settings. |
| fallback checks, held, frames, errors, native | Query attempts, coherent live samples including any held at startup, accepted panel writes from sampled states, failed reads and whether the current reader saw native touch input or a dropped packet. A high checks count with zero held and zero native events narrows the failure to the Linux input path or earlier. |
| first slot frame us | First accepted fallback frame on the panel link. Compare its timestamp with FE touch HID. A prior pen click may already have consumed the first HID message. |

The Linux fixtures cover idle and held startup, nonzero slots, tracking ID zero, unfilled slot tails, torn reads, rotation, drag, release on query failure, stream precedence and exact sysfs parsing. No physical input was generated by these checks. Use the same native input test filters as in [FE14](FE14-touch.md#host-checks).
