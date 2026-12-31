// SPDX-License-Identifier: MIT
package dev.onemacos.fe;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.pm.FeatureInfo;
import android.content.pm.PackageManager;
import android.graphics.Typeface;
import android.hardware.biometrics.BiometricManager;
import android.hardware.biometrics.BiometricPrompt;
import android.graphics.drawable.GradientDrawable;
import android.os.*;
import android.view.*;
import android.widget.*;
import com.fahadali.oneos.core.model.OneiosGpuSupport;
import java.util.Locale;
import java.util.concurrent.atomic.AtomicBoolean;

public final class Preflight extends Activity {
    private static final int BLUE = 0xff9ec4ff, INK = 0xff10131a, WHITE = 0xfff4f6fb, CARD = 0xff20242c,
                             DIM = 0xffb5bdcc, AMBER = 0xffffce89;
    private static final AtomicBoolean ACTIVE = new AtomicBoolean();
    private enum Step { SETUP, PREPARE, CHECK, BOOT, LOGS, RESTORE, REMOVE }
    private Step next = Step.SETUP;
    private boolean eligible;
    private TextView title, detail, note, log, space;
    private Button primary, logs, restore, remove;
    private ProgressBar progress;
    private String device;
    private final StringBuilder history = new StringBuilder();
    private int lastReport = -1;

    private int dp(int x) {
        return Math.round(x * getResources().getDisplayMetrics().density);
    }
    private GradientDrawable fill(int color) {
        GradientDrawable bg = new GradientDrawable();
        bg.setColor(color);
        bg.setCornerRadius(dp(24));
        return bg;
    }
    private LinearLayout panel(LinearLayout parent) {
        LinearLayout l = new LinearLayout(this);
        l.setOrientation(LinearLayout.VERTICAL);
        l.setBackground(fill(CARD));
        l.setPadding(dp(22), dp(17), dp(22), dp(19));
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(-1, -2);
        lp.setMargins(0, dp(14), 0, 0);
        parent.addView(l, lp);
        return l;
    }
    private TextView text(LinearLayout p, String label, int size, int color) {
        TextView t = new TextView(this);
        t.setText(label);
        t.setTextColor(color);
        t.setTextSize(size);
        t.setLineSpacing(dp(2), 1);
        t.setPadding(0, dp(4), 0, dp(4));
        p.addView(t);
        return t;
    }
    private Button button(LinearLayout p, String s, int bg, int fg, Runnable action) {
        Button b = new Button(this);
        b.setText(s);
        b.setTextSize(16);
        b.setAllCaps(false);
        b.setBackground(fill(bg));
        b.setTextColor(fg);
        b.setOnClickListener(v -> action.run());
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(-1, -2);
        lp.setMargins(0, dp(10), 0, 0);
        p.addView(b, lp);
        return b;
    }
    @Override
    public void onCreate(Bundle state) {
        super.onCreate(state);
        String api = null;
        for (FeatureInfo f : getPackageManager().getSystemAvailableFeatures()) {
            if (PackageManager.FEATURE_VULKAN_HARDWARE_VERSION.equals(f.name))
                api = ((f.version >>> 22) & 1023) + "." + ((f.version >>> 12) & 1023) + "."
                    + (f.version & 4095);
        }
        OneiosGpuSupport.Facts facts =
            new OneiosGpuSupport.Facts(Build.MODEL, Build.DEVICE, Build.SOC_MODEL, "", "", api);
        eligible = OneiosGpuSupport.INSTANCE.evaluateFe(facts) == OneiosGpuSupport.Result.Unknown.INSTANCE;
        device = Build.MODEL + "  ·  " + Build.DEVICE + "  ·  " + Build.SOC_MODEL + "  ·  Vulkan " + api;
        ScrollView scroll = new ScrollView(this);
        scroll.setBackgroundColor(INK);
        LinearLayout body = new LinearLayout(this);
        body.setOrientation(LinearLayout.VERTICAL);
        scroll.addView(body);
        scroll.setOnApplyWindowInsetsListener((v, i) -> {
            android.graphics.Insets edges =
                i.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
            int pad = Math.max(dp(18), (v.getWidth() - dp(700)) / 2);
            v.setPadding(pad + edges.left, dp(18) + edges.top, pad + edges.right, dp(28) + edges.bottom);
            return i;
        });
        setContentView(scroll);
        text(body, "OneMacOS FE 11 Test", 34, WHITE).setTypeface(Typeface.DEFAULT_BOLD);
        text(body, "Experimental   •   " + device, 14, DIM);
        LinearLayout guest = panel(body);
        text(guest, "macOS 27.2.1", 26, WHITE).setTypeface(Typeface.DEFAULT_BOLD);
        text(guest, "26B131   /   Native ARM64 iKernel   /   Samsung Vulkan", 15, BLUE);
        space = text(guest, "", 14, DIM);
        text(guest,
            "Keep FE 7 installed. Setup updates the shared runtime and reuses your prepared guest. "
                + "Use only one controller at a time. Restore the FE 7 runtime here before going back.",
            15, DIM);
        LinearLayout setup = panel(body);
        title = text(setup, "", 20, WHITE);
        title.setTypeface(Typeface.DEFAULT_BOLD);
        detail = text(setup, "", 16, DIM);
        progress = new ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal);
        progress.setIndeterminate(true);
        setup.addView(progress, new LinearLayout.LayoutParams(-1, dp(10)));
        primary = button(setup, "", BLUE, INK, this::advance);
        note = text(setup, "", 14, AMBER);
        LinearLayout recovery = panel(body);
        text(recovery, "Return to One UI", 19, WHITE).setTypeface(Typeface.DEFAULT_BOLD);
        text(recovery,
            "Hold both volume keys for 3 seconds. If the tablet stays frozen, hold the Side key and Volume "
                + "Down for at least 7 seconds to restart. Unsaved work may be lost. If finger touch fails "
                + "in One UI, restart with the S Pen or keyboard and stop testing.",
            15, DIM);
        LinearLayout tools = panel(body);
        text(tools, "Device report", 19, WHITE).setTypeface(Typeface.DEFAULT_BOLD);
        logs = button(tools, "Read session logs", 0xff313947, BLUE, () -> start(Step.LOGS));
        button(tools, "Copy report", 0xff313947, BLUE, () -> {
            getSystemService(ClipboardManager.class)
                .setPrimaryClip(ClipData.newPlainText(
                    "OneMacOS-FE", device + "\n" + space.getText() + "\n" + note.getText() + "\n" + history));
            Toast.makeText(this, "Copied. Review private details before sharing.", Toast.LENGTH_LONG).show();
        });
        log = text(tools, "", 13, DIM);
        log.setTypeface(Typeface.MONOSPACE);
        log.setTextIsSelectable(true);
        log.setMaxLines(20);
        for (Display.Mode m : getDisplay().getSupportedModes())
            append(m.getPhysicalWidth() + " × " + m.getPhysicalHeight() + "   " + m.getRefreshRate() + " Hz");
        for (int id : InputDevice.getDeviceIds()) {
            InputDevice i = InputDevice.getDevice(id);
            if (i != null && (i.isExternal() || i.supportsSource(InputDevice.SOURCE_TOUCHSCREEN)))
                append(i.getName());
        }
        restore = button(body, "Restore FE 7 runtime", CARD, BLUE, () ->
            new AlertDialog.Builder(this).setTitle("Restore FE 7 runtime?")
                .setMessage("This replaces the runtime and removes the FE 11 Bluetooth job if installed. "
                    + "It keeps your guest, downloads and logs. "
                    + "Wait for confirmation before opening the original FE 7 app.")
                .setNegativeButton("Cancel", null)
                .setPositiveButton("Restore", (dlg, i) -> start(Step.RESTORE)).show());
        remove = button(body, "Remove FE runtime and guest", CARD, AMBER, () -> confirm(Step.REMOVE));
        text(body, "Built on OneiOS, OneOS and iDroid   ·   FE 11 Test", 13, DIM);
        show("Check finger touch in One UI first. Desktop services and apps may still crash.");
    }
    private void append(String line) {
        history.append(line).append('\n');
        if (history.length() > 64000) {
            history.delete(0, 16000);
            if (lastReport >= 0)
                lastReport = Math.max(0, lastReport - 16000);
        }
        int start = history.length();
        for (int i = 0; i < 18 && start > 0; i++) start = history.lastIndexOf("\n", start - 2) + 1;
        log.setText(history.substring(start));
    }
    private void show(String status) {
        space.setText(String.format(Locale.ROOT, "%.2f GB available on /data",
            new StatFs(Environment.getDataDirectory().getPath()).getAvailableBytes() / 10_000_000L / 100.0));
        progress.setVisibility(View.GONE);
        primary.setEnabled(eligible);
        logs.setEnabled(eligible);
        restore.setEnabled(eligible);
        remove.setEnabled(eligible);
        note.setText(status);
        if (!eligible) {
            title.setText("Unavailable on this device");
            detail.setText("Requires SM-X520, gts10fewifi, Exynos 1580 and Vulkan 1.3 or later.");
            primary.setText("Device check failed");
            primary.setAlpha(.45f);
            return;
        }
        switch (next) {
            case SETUP:
                title.setText("1   Set up and check graphics");
                detail.setText("Verify the included runtime, open hardware Metal and check pixels, "
                    + "synchronization and display modes while One UI stays active.");
                primary.setText("Set up and check GPU");
                break;
            case PREPARE:
                title.setText("2   Prepare macOS");
                detail.setText("Preparation requires 60 GB free. Extra space is recommended. Use Wi-Fi. "
                    + "The download is about 13.7 GB. You can retry if interrupted.");
                primary.setText("Download and prepare macOS");
                break;
            case CHECK:
                title.setText("3   Check readiness");
                detail.setText("Check the installed guest, hardware graphics, volume keys, battery and "
                    + "recovery tools. Android stays active.");
                primary.setText("Run full preflight");
                break;
            case BOOT:
                title.setText("4   Experimental takeover");
                detail.setText("Review the report first. Save your work and check both volume buttons. The "
                    + "first test should be a brief boot followed by a return to Android.");
                primary.setText("Switch to macOS");
                break;
            default:
                throw new IllegalStateException();
        }
    }
    private void advance() {
        if (next == Step.BOOT)
            confirm(next);
        else
            start(next);
    }
    private void confirm(Step action) {
        boolean boot = action == Step.BOOT;
        CheckBox ack = new CheckBox(this);
        ack.setText(boot ? "I saved my work and verified both volume keys."
                         : "I have backed up any guest data I need.");
        ack.setPadding(dp(8), dp(12), dp(14), dp(12));
        LinearLayout checks = new LinearLayout(this);
        checks.setOrientation(LinearLayout.VERTICAL);
        checks.setPadding(dp(20), 0, dp(20), 0);
        Button finger = button(checks, "Tap here with a finger to test touch", BLUE, INK, () -> {});
        finger.setVisibility(boot ? View.VISIBLE : View.GONE);
        checks.addView(ack);
        CheckBox verify = new CheckBox(this);
        if (boot && getSystemService(BiometricManager.class).canAuthenticate(
                BiometricManager.Authenticators.BIOMETRIC_STRONG) == BiometricManager.BIOMETRIC_SUCCESS) {
            verify.setText("Confirm this switch with One UI biometrics");
            checks.addView(verify);
        }
        // A new physical finger tap is required for each switch. Pen and mouse
        // remain available for recovery, reports and all non-takeover actions.
        boolean[] touchPassed = { !boot };
        AlertDialog d =
            new AlertDialog.Builder(this)
                .setTitle(boot ? "Stop One UI and switch?" : "Delete this FE installation?")
                .setMessage(boot ? "FE 5 caused a reported loss of finger touch in One UI until restart. "
                            + "Side turns the backlight off or on without locking. Use the Mac menu to lock. Hold both volume keys for 3 seconds to return. "
                            + "If frozen, hold Side and Volume Down for at least 7 seconds."
                                 : "This permanently deletes the FE runtime, macOS installation, guest data, "
                            + "downloads and logs. Only continue after returning to One UI.")
                .setView(checks)
                .setNegativeButton("Cancel", null)
                .setPositiveButton(boot ? "Continue" : "Delete FE data",
                    (dlg, i) -> {
                        if (touchPassed[0] && ack.isChecked() && (!boot || next == Step.BOOT))
                            if (boot) approveSession(verify.isChecked()); else start(action);
                    })
                .create();
        d.show();
        d.getButton(AlertDialog.BUTTON_POSITIVE).setEnabled(false);
        finger.setOnTouchListener((v, e) -> {
            if (e.getActionMasked() == MotionEvent.ACTION_DOWN && e.isFromSource(InputDevice.SOURCE_TOUCHSCREEN)
                && e.getToolType(0) == MotionEvent.TOOL_TYPE_FINGER && e.getDevice() != null
                && !e.getDevice().isExternal() && !e.getDevice().isVirtual()) {
                touchPassed[0] = true;
                finger.setText("Finger touch detected in One UI");
                d.getButton(AlertDialog.BUTTON_POSITIVE).setEnabled(ack.isChecked());
            }
            return false;
        });
        ack.setOnCheckedChangeListener(
            (v, checked) -> d.getButton(AlertDialog.BUTTON_POSITIVE).setEnabled(checked && touchPassed[0]));
    }
    private CancellationSignal biometric;
    private void approveSession(boolean verify) {
        if (!verify) {
            sessionNetwork();
            return;
        }
        CancellationSignal auth = new CancellationSignal();
        biometric = auth;
        new BiometricPrompt.Builder(this)
            .setTitle("Approve this macOS session")
            .setSubtitle("One UI verifies you before switching. macOS unlock is separate.")
            .setAllowedAuthenticators(BiometricManager.Authenticators.BIOMETRIC_STRONG)
            .setNegativeButton("Cancel", getMainExecutor(), (dlg, which) -> auth.cancel())
            .build().authenticate(auth, getMainExecutor(), new BiometricPrompt.AuthenticationCallback() {
                @Override public void onAuthenticationSucceeded(BiometricPrompt.AuthenticationResult result) {
                    if (biometric != auth || auth.isCanceled() || isFinishing() || isDestroyed() || next != Step.BOOT)
                        return;
                    biometric = null;
                    sessionNetwork();
                }
                @Override public void onAuthenticationError(int code, CharSequence error) {
                    if (biometric == auth) {
                        biometric = null;
                        note.setText("Switch cancelled. " + error);
                    }
                }
            });
    }
    @Override protected void onStop() {
        if (biometric != null) {
            biometric.cancel();
            biometric = null;
        }
        super.onStop();
    }

    // Credentials never enter saved instance state, command arguments or the report.
    private void sessionNetwork() {
        LinearLayout form = new LinearLayout(this);
        form.setOrientation(LinearLayout.VERTICAL);
        form.setPadding(dp(24), dp(12), dp(24), dp(8));
        EditText name = new EditText(this);
        EditText key = new EditText(this);
        name.setHint("Network name (SSID)");
        key.setHint("Wi-Fi password");
        key.setInputType(android.text.InputType.TYPE_CLASS_TEXT
            | android.text.InputType.TYPE_TEXT_VARIATION_PASSWORD);
        for (EditText field : new EditText[]{name, key}) {
            field.setSingleLine(true);
            field.setSaveEnabled(false);
            field.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS);
            field.setImeOptions(android.view.inputmethod.EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING);
            form.addView(field);
        }
        AlertDialog d = new AlertDialog.Builder(this).setTitle("Wi-Fi for this session")
            .setMessage("One UI disconnects during takeover. Enter a personal network for one join attempt, or continue offline. FE does not save the password.")
            .setView(form).setNegativeButton("Cancel", null)
            .setNeutralButton("Start offline", (dlg, i) -> start(Step.BOOT))
            .setPositiveButton("Join and start", null).create();
        d.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
        d.setOnDismissListener(ignored -> { key.getText().clear(); name.getText().clear(); });
        d.show();
        d.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v -> {
            byte[] ssid = name.getText().toString().getBytes(java.nio.charset.StandardCharsets.UTF_8);
            java.nio.ByteBuffer secret = java.nio.charset.StandardCharsets.UTF_8.encode(
                java.nio.CharBuffer.wrap(key.getText()));
            try {
                if (ssid.length < 1 || ssid.length > 32) {
                    name.setError("Use 1 to 32 bytes");
                    return;
                }
                if (secret.remaining() < 8 || secret.remaining() > 63) {
                    key.setError("Use an 8 to 63 byte personal Wi-Fi password");
                    return;
                }
                byte[] packet = new byte[106];
                packet[0] = (byte)ssid.length;
                System.arraycopy(ssid, 0, packet, 1, ssid.length);
                packet[39] = 1;
                packet[40] = (byte)secret.remaining();
                secret.get(packet, 41, secret.remaining());
                packet[105] = 1;
                d.dismiss();
                start(Step.BOOT, packet);
            } finally {
                secret.clear();
                while (secret.hasRemaining()) secret.put((byte)0);
            }
        });
    }
    private void start(Step action) {
        start(action, new byte[106]);
    }
    private void start(Step action, byte[] request) {
        if (!eligible || !ACTIVE.compareAndSet(false, true)) {
            java.util.Arrays.fill(request, (byte)0);
            return;
        }
        // Repeated reads of one session replace the previous copy. Keep preflight evidence.
        if (action == Step.LOGS) {
            if (lastReport >= 0)
                history.setLength(lastReport);
            lastReport = history.length();
        } else {
            lastReport = -1;
        }
        primary.setEnabled(false);
        logs.setEnabled(false);
        restore.setEnabled(false);
        remove.setEnabled(false);
        progress.setVisibility(View.VISIBLE);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        note.setText("Waiting for temporary root…");
        Step current = next;
        new Thread(() -> {
            Step after = current;
            String message;
            try (Stage s = new Stage(getApplicationInfo().sourceDir, action == Step.RESTORE, line -> runOnUiThread(() -> {
                append(line);
                note.setText(line.replace("@@STEP ", "").replace("@@OK receive runtime ", "Installing "));
            }))) {
                if (action != Step.LOGS && action != Step.REMOVE
                    && getSystemService(PowerManager.class).getCurrentThermalStatus()
                        >= PowerManager.THERMAL_STATUS_SEVERE)
                    throw new IllegalStateException("Let the tablet cool before testing.");
                switch (action) {
                    case SETUP:
                        s.install();
                        after = s.probe() ? Step.CHECK : Step.PREPARE;
                        message = "Off-screen checks passed. Live display remains unverified.";
                        break;
                    case PREPARE:
                        s.prepare();
                        after = Step.CHECK;
                        message = "macOS root prepared.";
                        break;
                    case CHECK:
                        s.check();
                        after = Step.BOOT;
                        message = "Preflight passed. Check input and app windows before continued use.";
                        break;
                    case BOOT:
                        s.switchAfterConfirmation(getPackageManager().getPackageInfo(getPackageName(), 0).getLongVersionCode(), request);
                        after = Step.SETUP;
                        message = "Switch requested. If Android stays active, read the session logs.";
                        break;
                    case LOGS:
                        s.logs();
                        message = "Review the session report before sharing.";
                        break;
                    case RESTORE:
                        s.install();
                        after = Step.SETUP;
                        message = "FE 7 runtime restored. Open the original FE 7 app.";
                        break;
                    case REMOVE:
                        s.removeAfterConfirmation();
                        after = Step.SETUP;
                        message = "FE runtime and guest removed.";
                        break;
                    default:
                        throw new IllegalStateException();
                }
            } catch (Exception ex) {
                if (action == Step.RESTORE)
                    after = Step.SETUP;
                if (action == Step.BOOT)
                    after = Step.CHECK;
                message = ex.toString();
            } finally {
                java.util.Arrays.fill(request, (byte)0);
            }
            Step result = after;
            String status = message;
            runOnUiThread(() -> {
                ACTIVE.set(false);
                getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
                next = result;
                append(status);
                show(status);
            });
        }, "FE-" + action.name()).start();
    }
}
