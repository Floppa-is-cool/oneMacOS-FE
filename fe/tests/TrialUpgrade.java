// SPDX-License-Identifier: MIT
package dev.onemacos.fe;

import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.security.MessageDigest;
import java.util.HexFormat;
import java.util.Map;
import java.util.zip.ZipEntry;
import java.util.zip.ZipFile;

/** Generate the launcher's actual migration scripts for an isolated host fixture. */
public final class TrialUpgrade {
    private static String hash(InputStream stream) throws Exception {
        try (stream) {
            MessageDigest md = MessageDigest.getInstance("SHA-256");
            stream.transferTo(new java.security.DigestOutputStream(java.io.OutputStream.nullOutputStream(), md));
            return HexFormat.of().formatHex(md.digest());
        }
    }

    // Exercise the same FE7 overlay and paths used by the installer, including
    // assets that the old and new runtimes intentionally share.
    @SuppressWarnings("unchecked")
    private static void verifyAssets(Stage stage) throws Exception {
        var entry = Stage.class.getDeclaredMethod("entry", String.class);
        entry.setAccessible(true);
        var zipField = Stage.class.getDeclaredField("zip");
        zipField.setAccessible(true);
        ZipFile zip = (ZipFile)zipField.get(stage);
        var pin = Stage.class.getDeclaredField("list");
        pin.setAccessible(true);
        var prior13 = Stage.class.getDeclaredField("FE13_LIST");
        prior13.setAccessible(true);
        var list = (ZipEntry)entry.invoke(stage, "runtime.sha256");
        if (!hash(zip.getInputStream(list)).equals(pin.get(stage)))
            throw new AssertionError(list.getName());
        for (String section : new String[]{"files", "setup"}) {
            var field = Stage.class.getDeclaredField(section);
            field.setAccessible(true);
            var files = (Map<String, String>)field.get(stage);
            boolean runtime = section.equals("files");
            if (files.size() != (runtime ? 49 : 4)) throw new AssertionError(section);
            if (runtime && !Pins.SWITCH.equals(files.get("scripts/oneios_switch.sh")))
                throw new AssertionError("Mismatched switch");
            for (var item : files.entrySet()) {
                var e = (ZipEntry)entry.invoke(stage, (runtime ? "runtime/" : "") + item.getKey());
                if (!hash(zip.getInputStream(e)).equals(item.getValue()))
                    throw new AssertionError(e.getName());
            }
        }
        System.out.println("Verified " + list.getName() + ", 49 runtime and 4 setup assets");
    }

    private static void reportFixture() throws Exception {
        String early = "ikernel: FE Wi-Fi: guest start with lease";
        String late = "ikernel: FE Wi-Fi: link ipv4=1 gateway=1 default=1 nameservers=2 elapsed_s=183";
        String repeated = "ikernel: FE Wi-Fi: carrier recheck";
        var lines = java.util.List.of("ikernel: wifi control: link down (reason 4)",
            "ikernel: FE Wi-Fi: reconnect attempt 1", "ikernel: bt: stage serial open",
            "ikernel: FE Wi-Fi: reconnect retry in 3s", "ikernel: FE Wi-Fi: reconnect retry in 6s",
            "ikernel: FE GPU: inline fallback", "ikernel: FE GPU: shared batches=1 last_bytes=4096",
            "ikernel: FE motion drag swap-to-rx n=32 total=32 sum_us=35550 us p50=1111 p95=1115 p99=1120 max=1120",
            "ikernel: FE motion scroll rx-to-kms n=32 total=32 sum_us=35550 us p50=1111 p95=1115 p99=1120 max=1120",
            "ikernel: bt: stage LE advertisement", "ikernel: bt: stage Classic SSP complete",
            "ikernel: bt: stage H4 offered", "ikernel: bt: stage registry ready",
            "ikernel: bt: stage H4 callout", "ikernel: bt: stage serial rate set",
            "ikernel: bt: stage match IOBluetoothHCIController miss",
            "ikernel: bt: stage property transport-speed hit",
            "ikernel: Mac DNS: TCP retry", "ikernel: Mac DNS: TCP answer",
            "FE touch startup reports=220",
            "ikernel: FE motion drag kms n=32 total=32 sum_us=355500 us p50=11111 p95=11150 p99=11200 max=11200 fps_x100=9001",
            "ikernel: FE load us=7000000 input=scroll cpu_permille=423 used_mib=5102 case_dc=317 cell_dc=254 soc_dc=-1",
            "ikernel: FE launch pid 189 setup_us=37611 cpu_us=9940 hint=skipped",
            "ikernel: jetsam: batch recovered after 2, available 999000 kB",
            "ikernel: guest reboot requested by pid 1, flags 0x8: ending guest session",
            "ikernel: bt: stage probe controller miss", "ikernel: bt: stage wake open",
            "ikernel: input: released silent touchscreen on wake",
            "FE touch ready node=10 tsp=1 pm=unsupported live=0 inhibited=0 enabled=? irq=173 chip=himax",
            "ikernel: side key: lock shortcut sent", "ikernel: side key: brightness 50%",
            "FE touch handoff adopted",
            "FE touch fallback checks=31 held=3 frames=2 errors=0 native=0",
            "FE touch first slot frame us 19",
            "ikernel: enter_image pid 12 /System/Applications/App Store.app/Contents/MacOS/App Store",
            "ikernel: pid 13 (/System/Library/PrivateFrameworks/CommerceKit.framework/Versions/A/Resources/commerce) exits, status 0",
            "FE touch summary syn=1 button=1 down=1 pos=3 drops=0 recovered=0 misses=0 sent=1 rejected=0 wheel=0",
            "FE touch HID ready us 17",
            "thermal: nominal: case 30.0 C, SoC 45.0 C (zone1), battery 33.0 C");
        Files.writeString(Path.of("fixture"), early + "\n" + (repeated + "\n").repeat(90)
            + String.join(" SECRET\n", lines) + " SECRET\n\0" + late + " SECRET\n"
            + "ikernel: FE Wi-Fi: password SECRET\nikernel: bt: stage address SECRET\n");
        var p = new ProcessBuilder("sh", "-ec", "f=fixture\n" + Stage.events()).inheritIO()
            .redirectOutput(ProcessBuilder.Redirect.PIPE).start();
        String output = new String(p.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        if (p.waitFor() != 0 || !output.contains(early) || !output.contains(late)
            || output.lines().filter(repeated::equals).count() != 58 || output.contains("SECRET")
            || !output.lines().toList().containsAll(lines)) throw new AssertionError(output);
        System.out.println("Filtered first and late events, omitted unexpected fields");
    }

    public static void main(String[] args) throws Exception {
        reportFixture();
        if (!Stage.failureMessage("PREFLIGHT REFUSED: battery at 28% and not charging", 2).contains("30%")
            || !Stage.failureMessage("Temporary root required", 2).contains("root access")
            || Stage.failureMessage("unknown", 2).contains("root"))
            throw new AssertionError("Preflight cause misreported");
        var upgrade = Stage.class.getDeclaredMethod("upgrade", String.class);
        upgrade.setAccessible(true);
        var pin = Stage.class.getDeclaredField("FE16_LIST");
        pin.setAccessible(true);
        var prior17 = Stage.class.getDeclaredField("FE17_LIST");
        prior17.setAccessible(true);
        var prior18 = Stage.class.getDeclaredField("FE18_LIST");
        prior18.setAccessible(true);
        var prior13 = Stage.class.getDeclaredField("FE13_LIST");
        prior13.setAccessible(true);
        String previous;
        try (ZipFile zip = new ZipFile(args[0]);
             InputStream list = zip.getInputStream(zip.getEntry("assets/fe/runtime.sha256"))) {
            previous = HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(list.readAllBytes()));
        }
        boolean storefront = previous.equals(pin.get(null)) || previous.equals(prior17.get(null))
            || previous.equals(prior18.get(null));
        if ((!storefront && !previous.equals(prior13.get(null))) || previous.equals(Pins.LIST))
            throw new AssertionError("Expected FE 13, 16, 17 or 18 and a distinct FE 19 manifest");
        for (boolean old : new boolean[]{false, true}) {
            try (Stage s = new Stage(args[1], old, ignored -> {})) {
                verifyAssets(s);
                String script = (String)upgrade.invoke(s, previous);
                if (script.contains("--disable-bluetooth") != old || script.contains("--disable-storefront") != (old && storefront))
                    throw new AssertionError("Rollback must undo only the jobs supported by this runtime");
                var earlier = Stage.class.getDeclaredField("FE14_LIST");
                earlier.setAccessible(true);
                String legacy = (String)upgrade.invoke(s, earlier.get(null));
                if (legacy.contains("--disable-bluetooth") != old || legacy.contains("--disable-storefront"))
                    throw new AssertionError("FE14 can only undo its Bluetooth job on rollback");
                Files.writeString(Path.of(old ? "rollback.sh" : "update.sh"), "set -eu\n" + script);
                if (old) {
                    String restore = (String)upgrade.invoke(s, Pins.LIST);
                    if (!restore.contains("--disable-storefront") || !restore.contains("--disable-bluetooth"))
                        throw new AssertionError("FE19 rollback must undo both generated jobs");
                    Files.writeString(Path.of("restore.sh"), "set -eu\n" + restore);
                }
            }
        }
        Files.writeString(Path.of("new-list"), Pins.LIST + "\n");
    }
}
