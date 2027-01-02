// SPDX-License-Identifier: MIT
package dev.onemacos.fe;

import android.app.Activity;
import android.net.Uri;
import android.webkit.*;
import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.util.function.Consumer;
import org.json.JSONObject;

/** Local switcher. Only the packaged main document receives a message port. */
final class Launcher extends WebView {
    private static final String ORIGIN = "https://appassets.androidplatform.net";
    private static final String HOME = ORIGIN + "/home/";
    private static final String INDEX = HOME + "index.html";
    private WebMessagePort port;

    Launcher(Activity activity, Consumer<String> handle) {
        super(activity);
        setBackgroundColor(0xff171532);
        setFilterTouchesWhenObscured(true);
        WebSettings settings = getSettings();
        settings.setAllowFileAccess(false);
        settings.setAllowContentAccess(false);
        settings.setBlockNetworkLoads(true);
        settings.setCacheMode(WebSettings.LOAD_NO_CACHE);
        settings.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);
        settings.setDomStorageEnabled(true); // Appearance only.
        settings.setJavaScriptEnabled(true);
        setWebViewClient(new WebViewClient() {
            @Override public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
                return true;
            }
            @Override public WebResourceResponse shouldInterceptRequest(WebView view, WebResourceRequest request) {
                String url = request.getUrl().toString();
                if (url.startsWith(HOME) && "GET".equals(request.getMethod())) {
                    String file = url.substring(HOME.length());
                    String type = switch (file) {
                        case "index.html" -> "text/html";
                        case "switcher.js" -> "application/javascript";
                        case "style.css" -> "text/css";
                        case "assets/tab-s10-fe.jpg" -> "image/jpeg";
                        case "assets/golden-gate.webp", "assets/golden-gate-dark.webp",
                             "assets/golden-gate-bridge.webp" -> "image/webp";
                        case "assets/finder.png", "assets/terminal.png",
                             "assets/settings.png", "assets/one-ui-home.png" -> "image/png";
                        case "assets/latin.woff2" -> "font/woff2";
                        default -> null;
                    };
                    if (type != null) {
                        try {
                            String encoding = type.startsWith("text/") || file.endsWith(".js") ? "UTF-8" : null;
                            return new WebResourceResponse(type, encoding, getContext().getAssets().open("home/" + file));
                        } catch (IOException ignored) {
                            // Fail closed on missing assets.
                        }
                    }
                }
                WebResourceResponse denied = new WebResourceResponse(
                    "text/plain", "UTF-8", new ByteArrayInputStream(new byte[0]));
                denied.setStatusCodeAndReasonPhrase(404, "Not Found");
                return denied;
            }
            @Override public void onPageStarted(WebView view, String url, android.graphics.Bitmap icon) {
                if (port != null) port.close();
                port = null;
            }
            @Override public void onPageFinished(WebView view, String url) {
                if (port != null || !INDEX.equals(url) || !INDEX.equals(getUrl()) || activity.isDestroyed()) return;
                WebMessagePort[] pair = createWebMessageChannel();
                port = pair[0];
                port.setWebMessageCallback(new WebMessagePort.WebMessageCallback() {
                    @Override public void onMessage(WebMessagePort from, WebMessage event) {
                        String data = event.getData();
                        if (port == pair[0] && data != null && !activity.isFinishing() && !activity.isDestroyed()
                            && INDEX.equals(getUrl()) && ("ready".equals(data) || activity.hasWindowFocus()))
                            handle.accept(data);
                    }
                });
                postWebMessage(new WebMessage("FE18", new WebMessagePort[]{pair[1]}), Uri.parse(ORIGIN));
            }
        });
        loadUrl(INDEX);
    }

    void send(JSONObject state) {
        if (port != null) port.postMessage(new WebMessage(state.toString()));
    }

    @Override public void destroy() {
        if (port != null) port.close();
        port = null;
        super.destroy();
    }
}
