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
    private static final String OWN = "[ ! -L .fe-owner ] && [ \"$(cat .fe-owner)\" = " + Pins.LIST
        + " ] || { echo 'Existing OneiOS stage left untouched'; exit 2; }\n";
    private static String verify(String file, String hash) {
        return "[ -f " + file + " ] && [ ! -L " + file + " ] || exit 2\n"
            + "echo '" + hash + "  " + file + "' | sha256sum -c -\n";
    }
    private final ZipFile zip;
    private final Consumer<String> report;
    private final String helper, paired;
    private final Map<String, String> setup, files;

    Stage(String apk, Consumer<String> report) throws IOException {
        this.report = report;
        zip = new ZipFile(apk);
        setup = sums("setup.sha256");
        files = sums("runtime.sha256");
        helper = verify(H, Objects.requireNonNull(setup.get("oneios_root.sh")));
        paired = ROOT + ENTER + OWN + helper + verify("runtime.sha256", Pins.LIST)
            + verify("oneios_switch.sh", Pins.SWITCH)
            + verify("oneios_return.sh", Objects.requireNonNull(files.get("scripts/oneios_return.sh")))
            + "cmp config/xnuhost.conf runtime/lib/x520.conf\n";
    }
    public void close() throws IOException {
        zip.close();
    }
    private ZipEntry entry(String path) throws IOException {
        ZipEntry e = zip.getEntry("assets/fe/" + path);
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
                throw new IOException(
                    "Root operation incomplete (" + rc + "). Check the report and root grant.");
            if (failed != null)
                throw failed;
            return tail.toString();
        } finally {
            if (child.isAlive())
                child.destroyForcibly();
        }
    }
    private String run(String script, String expected) throws Exception {
        return run(script, Collections.emptyList(), expected);
    }
    // FE 2 through FE 4 used the same root helper and switch. Verify before changing either marker.
    // The existing installer replaces runtime/ only. Never remove the guest or scratch directory.
    private String upgrade(String priorList) {
        return "if [ -f .fe-owner ] && [ ! -L .fe-owner ] && [ \"$(cat .fe-owner)\" = " + priorList
            + " ]; then\n"
            + ("if pidof oneios-tool >/dev/null; then echo 'Finish preparation before updating'; exit 2; "
               + "fi\n")
            + helper + verify("runtime.sha256", priorList) + verify("oneios_switch.sh", Pins.SWITCH)
            + "[ ! -L runtime ] && [ ! -L config/xnuhost.conf ] && [ ! -L .fe-installed ] || exit 2\n"
            + ("(cd runtime && sha256sum -c ../runtime.sha256)\ncmp config/xnuhost.conf "
               + "runtime/lib/x520.conf\n")
            + "echo 'Updating FE runtime'\n[ ! -L .fe-owner.next ]\necho " + Pins.LIST
            + " > .fe-owner.next\n"
            + "if [ -f .fe-installed ]; then mv -f .fe-installed .fe-previous; fi\n"
            + "mv -f .fe-owner.next .fe-owner\nfi\n";
    }
    void install() throws Exception {
        String status = run(ROOT + "if [ ! -e \"$s\" ] && [ ! -L \"$s\" ]; then\n"
                + " if pidof xnuhost ikernel >/dev/null; then exit 2; fi\n"
                + " mkdir -m 700 \"$s\"\n" + ENTER + " echo " + Pins.LIST + " > .fe-owner\nfi\n" + ENTER
                + IDLE + upgrade(FE2_LIST) + upgrade(FE3_LIST) + upgrade(FE4_LIST) + OWN
                + "if [ -e .fe-installed ]; then echo '@@INSTALLED'; fi\necho '@@STAGE'",
            "@@STAGE");
        if (status.contains("@@INSTALLED\n")) {
            run(paired + "echo '@@VERIFIED'", "@@VERIFIED");
            return;
        }
        run(ROOT + ENTER + OWN + IDLE + "mkdir -p bin config\n[ ! -L bin/helper.tmp ]\ncat > bin/helper.tmp\n"
                + verify("bin/helper.tmp", setup.get("oneios_root.sh"))
                + "chmod 700 bin/helper.tmp\nmv -f bin/helper.tmp " + H + "\necho '@@HELPER'",
            Collections.singletonList("oneios_root.sh"), "@@HELPER");
        List<String> payload = new ArrayList<>();
        StringBuilder cmd = new StringBuilder(ROOT + ENTER + OWN + IDLE + helper);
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
            + " 0.1.125-fe5 1 bin/xnuhost 1 0 none none none </dev/null\n"
            + verify("runtime.sha256", Pins.LIST) + verify("oneios_switch.sh", Pins.SWITCH)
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
        String result = run(paired + IDLE + "sh ./oneios_switch.sh --check", "PREFLIGHT OK");
        if (!result.contains("FE Vulkan probe OK\n") || !result.contains("Hardware Metal preflight: ok")
            || !result.contains("iKernel macOS root ready") || !result.contains("takeover=untested"))
            throw new IOException("Incomplete hardware or macOS evidence");
    }
    void switchAfterConfirmation() throws Exception {
        run(paired + IDLE + "sh " + H + " switch 5 1 takeover ikernel-metal", "@@OK switch");
    }
    void logs() throws Exception {
        // The latest host log stays in session/ until the next switch. Keep startup and
        // recent failures separately so frame timing messages cannot bury launch evidence.
        run(paired + "[ ! -L session ] || exit 2\nfor f in switch.log session/xnuhost.log return.log; do\n"
                + (" if [ -f \"$f\" ] && [ ! -L \"$f\" ]; then echo \"$f\"; tail -n 40 \"$f\"; "
                    + "fi\ndone\n")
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
                + " echo 'Desktop and application starts'\n"
                + " recent | LC_ALL=C grep -E 'ikernel: (enter_image|posix_spawn) .*/(Finder|Dock|WindowServer"
                + "|MenuBarAgent|WallpaperAgent|SystemUIServer|Wallpaper|WallpaperImageExtension|lsd"
                + "|TextEdit|Calculator|Safari|System Settings|Terminal|Preview)( |$)' | tail -n 14 | cut -c1-240\n"
                + " echo 'Guest faults and memory pressure'\n"
                + " recent | LC_ALL=C grep -E 'ikernel: (jetsam:|out of memory|fatal:|guest .*signal [0-9]"
                + "|host fault|os_fault_with_payload)|VK_ERROR_|device lost|GPU fault' | tail -n 10 | cut -c1-240\n"
                + " echo 'First input events'\n"
                + " recent | LC_ALL=C grep -E 'ikernel: (input: first touch|pen: first pointer)' | head -n 2 | cut -c1-160\n"
                + "fi\necho '@@LOGS'",
            "@@LOGS");
    }
    void removeAfterConfirmation() throws Exception {
        run(paired + IDLE + "cd / && sh " + DIR + "/" + H + " remove", "@@OK remove");
    }
}
