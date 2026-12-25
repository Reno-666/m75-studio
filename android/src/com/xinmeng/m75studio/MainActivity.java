package com.xinmeng.m75studio;

import android.Manifest;
import android.annotation.SuppressLint;
import android.app.Activity;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.pm.PackageManager;
import android.graphics.Color;
import android.hardware.usb.UsbDevice;
import android.hardware.usb.UsbManager;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.view.Window;
import android.webkit.JavascriptInterface;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;

import java.io.InputStream;

public class MainActivity extends Activity {
    private static final String ACTION_USB_PERMISSION = "com.xinmeng.m75studio.USB_PERMISSION";
    private WebView webView;
    private M75HidAndroid hid;

    private final BroadcastReceiver usbReceiver = new BroadcastReceiver() {
        @Override
        public void onReceive(Context context, Intent intent) {
            String action = intent.getAction();
            if (ACTION_USB_PERMISSION.equals(action)
                    || UsbManager.ACTION_USB_DEVICE_ATTACHED.equals(action)
                    || UsbManager.ACTION_USB_DEVICE_DETACHED.equals(action)) {
                hid.detectAndOpen(MainActivity.this, ACTION_USB_PERMISSION);
                pushEvent("{\"status\":" + hid.getStatusJson() + "}");
            }
        }
    };

    @SuppressLint("SetJavaScriptEnabled")
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        Window w = getWindow();
        w.setStatusBarColor(Color.parseColor("#0F0F23"));
        w.setNavigationBarColor(Color.parseColor("#0F0F23"));

        hid = new M75HidAndroid(this, this::pushEvent);

        webView = new WebView(this);
        webView.setBackgroundColor(Color.parseColor("#0F0F23"));
        WebSettings ws = webView.getSettings();
        ws.setJavaScriptEnabled(true);
        ws.setDomStorageEnabled(true);
        ws.setAllowFileAccess(true);
        ws.setMixedContentMode(WebSettings.MIXED_CONTENT_ALWAYS_ALLOW);

        webView.addJavascriptInterface(new JsBridge(), "M75Android");
        webView.setWebViewClient(new WebViewClient() {
            @Override
            public WebResourceResponse shouldInterceptRequest(WebView view, WebResourceRequest req) {
                Uri u = req.getUrl();
                if ("m75.local".equals(u.getHost())) {
                    String p = u.getPath();
                    if (p == null || p.equals("/") || p.isEmpty()) p = "/index.html";
                    String assetPath = "www" + p;
                    try {
                        InputStream is = getAssets().open(assetPath);
                        String mime = "text/plain";
                        if (p.endsWith(".html")) mime = "text/html";
                        else if (p.endsWith(".css")) mime = "text/css";
                        else if (p.endsWith(".js")) mime = "application/javascript";
                        else if (p.endsWith(".svg")) mime = "image/svg+xml";
                        else if (p.endsWith(".json")) mime = "application/json";
                        return new WebResourceResponse(mime, "UTF-8", is);
                    } catch (Exception ignored) { }
                }
                return super.shouldInterceptRequest(view, req);
            }
        });

        setContentView(webView);

        IntentFilter filter = new IntentFilter();
        filter.addAction(ACTION_USB_PERMISSION);
        filter.addAction(UsbManager.ACTION_USB_DEVICE_ATTACHED);
        filter.addAction(UsbManager.ACTION_USB_DEVICE_DETACHED);
        if (Build.VERSION.SDK_INT >= 33) {
            registerReceiver(usbReceiver, filter, Context.RECEIVER_NOT_EXPORTED);
        } else {
            registerReceiver(usbReceiver, filter);
        }

        requestRuntimePermissions();
        hid.detectAndOpen(this, ACTION_USB_PERMISSION);
        webView.loadUrl("https://m75.local/index.html");
    }

    private void requestRuntimePermissions() {
        if (Build.VERSION.SDK_INT >= 31) {
            if (checkSelfPermission(Manifest.permission.BLUETOOTH_CONNECT) != PackageManager.PERMISSION_GRANTED
                    || checkSelfPermission(Manifest.permission.RECORD_AUDIO) != PackageManager.PERMISSION_GRANTED) {
                requestPermissions(new String[]{
                        Manifest.permission.BLUETOOTH_CONNECT,
                        Manifest.permission.RECORD_AUDIO
                }, 101);
            }
        } else if (checkSelfPermission(Manifest.permission.RECORD_AUDIO) != PackageManager.PERMISSION_GRANTED) {
            requestPermissions(new String[]{Manifest.permission.RECORD_AUDIO}, 101);
        }
    }

    public void pushEvent(final String json) {
        runOnUiThread(() -> {
            if (webView != null) {
                String esc = json.replace("\\", "\\\\").replace("'", "\\'");
                webView.evaluateJavascript("window.__m75AndroidEvent && window.__m75AndroidEvent('" + esc + "');", null);
            }
        });
    }

    @Override
    protected void onDestroy() {
        super.onDestroy();
        try { unregisterReceiver(usbReceiver); } catch (Exception ignored) { }
        hid.close();
    }

    private class JsBridge {
        @JavascriptInterface
        public String dispatch(String path, String bodyJson) {
            return hid.handleApi(MainActivity.this, ACTION_USB_PERMISSION, path, bodyJson);
        }
    }
}
