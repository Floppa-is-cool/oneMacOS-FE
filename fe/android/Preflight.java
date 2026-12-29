// SPDX-License-Identifier: MIT
package dev.onemacos.fe;

import android.app.Activity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.pm.FeatureInfo;
import android.content.pm.PackageManager;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.os.Build;
import android.os.Bundle;
import android.os.PowerManager;
import android.view.Display;
import android.view.InputDevice;
import android.view.View;
import android.view.WindowInsets;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import com.fahadali.oneos.core.model.OneiosGpuSupport;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.util.concurrent.FutureTask;
import java.util.concurrent.TimeUnit;

public final class Preflight extends Activity {
    private static final int MINT = 0xff87e6cc, WHITE = 0xfff0f7fc, MUTED = 0xffa8c1d1, AMBER = 0xffffcd83;
    private LinearLayout content;
    private TextView status, log;
    private Button run;
    private int dp(int v) {
        return Math.round(v * getResources().getDisplayMetrics().density);
    }
    private TextView text(String value, int sp, int color) {
        TextView t = new TextView(this);
        t.setText(value);
        t.setTextSize(sp);
        t.setTextColor(color);
        t.setPadding(0, dp(6), 0, dp(6));
        t.setLineSpacing(dp(2), 1);
        content.addView(t);
        return t;
    }
    private Button button(String title, int bg, int fg) {
        Button b = new Button(this);
        b.setText(title);
        b.setAllCaps(false);
        b.setTextColor(fg);
        b.setTextSize(16);
        GradientDrawable g = new GradientDrawable();
        g.setColor(bg);
        g.setCornerRadius(dp(14));
        b.setBackground(g);
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(-1, dp(54));
        lp.setMargins(0, dp(10), 0, dp(10));
        content.addView(b, lp);
        return b;
    }
    @Override
    public void onCreate(Bundle state) {
        super.onCreate(state);
        ScrollView scroll = new ScrollView(this);
        scroll.setBackgroundColor(0xff0c1a25);
        content = new LinearLayout(this);
        content.setOrientation(LinearLayout.VERTICAL);
        scroll.addView(content);
        scroll.setOnApplyWindowInsetsListener((v, insets) -> {
            android.graphics.Insets edges =
                insets.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
            int pad = Math.max(dp(24), (v.getWidth() - dp(720)) / 2);
            v.setPadding(pad + edges.left, dp(18) + edges.top, pad + edges.right, dp(18) + edges.bottom);
            return insets;
        });
        setContentView(scroll);
        text("ONEMACOS-FE    /    EXPERIMENTAL     01", 13, MINT).setLetterSpacing(0.10f);
        text("Graphics preflight", 32, WHITE).setTypeface(Typeface.DEFAULT_BOLD);
        text("macOS 27.2.1   ·   iKernel   ·   Stock Vulkan", 16, MUTED);
        String version = null;
        for (FeatureInfo f : getPackageManager().getSystemAvailableFeatures()) {
            if (PackageManager.FEATURE_VULKAN_HARDWARE_VERSION.equals(f.name)) {
                version = ((f.version >>> 22) & 1023) + "." + ((f.version >>> 12) & 1023) + "."
                    + (f.version & 4095);
            }
        }
        OneiosGpuSupport.Facts facts =
            new OneiosGpuSupport.Facts(Build.MODEL, Build.DEVICE, Build.SOC_MODEL, "", "", version);
        boolean eligible =
            OneiosGpuSupport.INSTANCE.evaluateFe(facts) == OneiosGpuSupport.Result.Unknown.INSTANCE;
        text(Build.MODEL + "   /   " + Build.DEVICE + "   /   " + Build.SOC_MODEL, 19, WHITE);
        StringBuilder info = new StringBuilder("Android Vulkan  " + (version == null ? "unknown" : version));
        for (Display.Mode m : getDisplay().getSupportedModes()) {
            info.append("\n")
                .append(m.getPhysicalWidth())
                .append(" × ")
                .append(m.getPhysicalHeight())
                .append("   ")
                .append(m.getRefreshRate())
                .append(" Hz");
        }
        for (int id : InputDevice.getDeviceIds()) {
            InputDevice i = InputDevice.getDevice(id);
            if (i != null && (i.isExternal() || i.supportsSource(InputDevice.SOURCE_TOUCHSCREEN)))
                info.append("\n").append(i.getName());
        }
        text(info.toString(), 15, MUTED);
        status =
            text(eligible ? "Hardware unverified" : "Blocked by device or Vulkan requirements", 20, AMBER);
        text(eligible ? "Stage the matching runtime first. This check requests root, opens Reims and tests "
                        + "an off-screen buffer. Android stays active."
                      : "Requires SM-X520, gts10fewifi, Exynos 1580 and Android Vulkan 1.3 or later.",
            16, WHITE);
        run = button("Run hardware checks", eligible ? MINT : MUTED, 0xff072432);
        run.setEnabled(eligible);
        log = text("No device test has run.", 14, MUTED);
        log.setTypeface(Typeface.MONOSPACE);
        log.setTextIsSelectable(true);
        run.setOnClickListener(v -> {
            run.setEnabled(false);
            status.setText("Checking the staged runtime…");
            log.setText("");
            new Thread(this::probe, "FE-preflight").start();
        });
        button("Copy local report", 0xff203949, WHITE)
            .setOnClickListener(v
                -> getSystemService(ClipboardManager.class)
                       .setPrimaryClip(ClipData.newPlainText("FE",
                           Build.MODEL + " " + Build.DEVICE + " " + Build.SOC_MODEL + "\n" + info + "\n"
                               + status.getText() + "\n" + log.getText())));
        text("No session controls   ·   No network permissions", 13, MUTED);
    }

    private void probe() {
        Process p = null;
        try {
            if (getSystemService(PowerManager.class).getCurrentThermalStatus()
                >= PowerManager.THERMAL_STATUS_SEVERE)
                throw new IllegalStateException("Let the tablet cool before testing.");
            // Only a fixed command can be run. Pair both the verifier and the exact ordered stage list.
            String command = "cd /data/local/tmp/oneios && [ \"$(stat -c %u:%a .)\" = 0:700 ] && "
                + "[ ! -L /data/local/tmp/oneios ] && [ ! -L oneios_switch.sh ] && "
                + "echo '" + Pins.SWITCH + "  oneios_switch.sh' | sha256sum -c - && "
                + "echo '" + Pins.LIST + "  runtime.sha256' | sha256sum -c - && "
                + "exec /system/bin/sh ./oneios_switch.sh --fe-preflight";
            Process child = new ProcessBuilder("su", "-c", command).redirectErrorStream(true).start();
            p = child;
            child.getOutputStream().close();
            FutureTask<String> lines = new FutureTask<>(() -> {
                StringBuilder out = new StringBuilder();
                try (BufferedReader r = new BufferedReader(new InputStreamReader(child.getInputStream()))) {
                    for (String line; (line = r.readLine()) != null;) {
                        if (out.length() + line.length() > 32768)
                            throw new IllegalStateException("Probe output too long");
                        out.append(line).append('\n');
                    }
                }
                return out.toString();
            });
            new Thread(lines, "FE-output").start();
            if (!child.waitFor(100, TimeUnit.SECONDS))
                throw new IllegalStateException("Probe timed out");
            String output = lines.get(3, TimeUnit.SECONDS);
            boolean ok = child.exitValue() == 0 && output.endsWith("FE PREFLIGHT OK\n");
            finishProbe(ok, output.isEmpty() ? "Check root access and the staged runtime." : output);
        } catch (Exception e) {
            finishProbe(false, e.toString());
        } finally {
            if (p != null && p.isAlive())
                p.destroyForcibly();
        }
    }
    private void finishProbe(boolean ok, String result) {
        runOnUiThread(() -> {
            status.setText(ok ? "Off-screen checks passed" : "Preflight incomplete");
            status.setTextColor(ok ? MINT : AMBER);
            log.setText(result + "\nLive display and guest behavior remain unverified.");
            run.setEnabled(true);
        });
    }
}
