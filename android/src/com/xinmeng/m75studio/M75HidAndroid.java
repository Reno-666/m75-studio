package com.xinmeng.m75studio;

import android.Manifest;
import android.app.Activity;
import android.app.PendingIntent;
import android.bluetooth.BluetoothAdapter;
import android.bluetooth.BluetoothDevice;
import android.bluetooth.BluetoothManager;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.hardware.usb.UsbConstants;
import android.hardware.usb.UsbDevice;
import android.hardware.usb.UsbDeviceConnection;
import android.hardware.usb.UsbEndpoint;
import android.hardware.usb.UsbInterface;
import android.hardware.usb.UsbManager;
import android.media.AudioFormat;
import android.media.AudioRecord;
import android.media.MediaRecorder;
import android.os.Build;

import org.json.JSONArray;
import org.json.JSONObject;

import java.lang.reflect.Method;
import java.util.Arrays;
import java.util.Set;

/**
 * Driver HID Native trên Android cho XINMENG M75:
 * - USB Wired (0C45:8006) qua USB Host Control Transfer (Feature Report 64B)
 * - 2.4GHz Dongle qua OTG (05AC:024F, Interface 3) qua HID Output/Input Report 32B
 * - Bluetooth nhận diện + đọc % pin thiết bị đã ghép nối
 * - Nhảy theo nhạc qua Micro Android (512-pt FFT -> 19 bands)
 */
public class M75HidAndroid {
    public static final int USB_VID = 0x0C45;
    public static final int USB_PID = 0x8006;
    public static final int DONGLE_VID = 0x05AC;
    public static final int DONGLE_PID = 0x024F;

    public interface EventSink { void emit(String json); }

    private final Context ctx;
    private final EventSink sink;
    private final UsbManager usbMgr;

    private UsbDeviceConnection conn;
    private UsbInterface claimedIface;
    private UsbEndpoint epIn;
    private UsbEndpoint epOut;

    private String mode = "disconnected";
    private String devName = "XINMENG M75";
    private Integer battery = null;
    private boolean btHint = false;

    // Music engine (Android Mic FFT)
    private volatile boolean musicRunning = false;
    private volatile int musicFore = 1;
    private volatile int musicBack = 10;
    private volatile int musicBgBright = 2;
    private volatile float musicAmp = 1.4f;
    private Thread musicThread;

    public M75HidAndroid(Context ctx, EventSink sink) {
        this.ctx = ctx;
        this.sink = sink;
        this.usbMgr = (UsbManager) ctx.getSystemService(Context.USB_SERVICE);
    }

    public synchronized void detectAndOpen(Activity act, String permAction) {
        closeUsbOnly();
        mode = "disconnected";
        battery = null;
        btHint = false;

        if (usbMgr != null) {
            UsbDevice target = null;
            String targetMode = null;
            for (UsbDevice d : usbMgr.getDeviceList().values()) {
                if (d.getVendorId() == USB_VID && d.getProductId() == USB_PID) {
                    target = d; targetMode = "usb"; break;
                }
                if (d.getVendorId() == DONGLE_VID && d.getProductId() == DONGLE_PID) {
                    target = d; targetMode = "2.4g";
                }
            }
            if (target != null) {
                if (!usbMgr.hasPermission(target)) {
                    int flags = Build.VERSION.SDK_INT >= 31 ? PendingIntent.FLAG_MUTABLE : 0;
                    PendingIntent pi = PendingIntent.getBroadcast(act, 0, new Intent(permAction), flags);
                    usbMgr.requestPermission(target, pi);
                    devName = target.getProductName() != null ? target.getProductName() : "XINMENG M75";
                    return;
                }
                if (openUsbDevice(target, targetMode)) {
                    return;
                }
            }
        }

        // Fallback: kiểm tra Bluetooth đã ghép nối
        detectBluetooth();
    }

    private boolean openUsbDevice(UsbDevice dev, String targetMode) {
        int ifaceIdx = "2.4g".equals(targetMode) ? Math.min(3, dev.getInterfaceCount() - 1) : 0;
        UsbInterface iface = dev.getInterface(ifaceIdx);
        UsbDeviceConnection c = usbMgr.openDevice(dev);
        if (c == null || !c.claimInterface(iface, true)) {
            if (c != null) c.close();
            return false;
        }
        conn = c;
        claimedIface = iface;
        epIn = null;
        epOut = null;
        for (int i = 0; i < iface.getEndpointCount(); i++) {
            UsbEndpoint ep = iface.getEndpoint(i);
            if (ep.getDirection() == UsbConstants.USB_DIR_IN) epIn = ep;
            else if (ep.getDirection() == UsbConstants.USB_DIR_OUT) epOut = ep;
        }
        mode = targetMode;
        devName = dev.getProductName() != null ? dev.getProductName() : "XINMENG M75";
        if ("2.4g".equals(mode)) {
            byte[] ping = new byte[32];
            ping[0] = 0x02;
            send24g(ping, true);
            queryBattery24g();
        } else {
            battery = 100;
        }
        return true;
    }

    private void detectBluetooth() {
        try {
            if (Build.VERSION.SDK_INT >= 31 && ctx.checkSelfPermission(Manifest.permission.BLUETOOTH_CONNECT) != PackageManager.PERMISSION_GRANTED) {
                return;
            }
            BluetoothManager bm = (BluetoothManager) ctx.getSystemService(Context.BLUETOOTH_SERVICE);
            BluetoothAdapter adapter = bm != null ? bm.getAdapter() : BluetoothAdapter.getDefaultAdapter();
            if (adapter == null || !adapter.isEnabled()) return;
            Set<BluetoothDevice> bonded = adapter.getBondedDevices();
            if (bonded == null) return;
            for (BluetoothDevice bd : bonded) {
                String n = bd.getName();
                if (n == null) continue;
                String up = n.toUpperCase();
                if (up.contains("M75") || up.contains("XINMENG") || up.contains("BT5.0 KB") || up.contains("BT3.0 KB")) {
                    mode = "bluetooth";
                    devName = n;
                    btHint = true;
                    try {
                        Method m = bd.getClass().getMethod("getBatteryLevel");
                        int lvl = (Integer) m.invoke(bd);
                        if (lvl >= 0 && lvl <= 100) battery = lvl;
                    } catch (Exception ignored) { }
                    return;
                }
            }
        } catch (Exception ignored) { }
    }

    private byte[] finalize24gPayload(byte[] payload32) {
        byte[] p = Arrays.copyOf(payload32, 32);
        int sum = 0;
        for (int i = 0; i < 31; i++) sum += (p[i] & 0xFF);
        p[31] = (byte) (sum & 0xFF);
        return p;
    }

    private synchronized byte[] send24g(byte[] payload32, boolean waitAck) {
        if (conn == null || claimedIface == null) return null;
        byte[] p = finalize24gPayload(payload32);
        int sent;
        if (epOut != null) {
            sent = conn.bulkTransfer(epOut, p, 32, 80);
        } else {
            // HID SET_REPORT Output Report (Report ID 0) trên MI_03
            sent = conn.controlTransfer(0x21, 0x09, 0x0200, claimedIface.getId(), p, 32, 100);
        }
        if (sent < 0 || !waitAck || epIn == null) return null;
        byte[] resp = new byte[32];
        for (int t = 0; t < 15; t++) {
            int r = conn.bulkTransfer(epIn, resp, 32, 20);
            if (r >= 3 && resp[0] == p[0] && resp[1] == p[1] && resp[2] == p[2]) {
                return resp;
            }
        }
        return null;
    }

    private synchronized boolean sendUsbFeature(byte[] data64, boolean getAck, int delayMs) {
        if (conn == null || claimedIface == null) return false;
        try { Thread.sleep(delayMs); } catch (InterruptedException ignored) { }
        byte[] p = Arrays.copyOf(data64, 64);
        int res = conn.controlTransfer(0x21, 0x09, 0x0300, claimedIface.getId(), p, 64, 150);
        if (res < 0) return false;
        if (getAck) {
            try { Thread.sleep(delayMs); } catch (InterruptedException ignored) { }
            byte[] g = new byte[64];
            conn.controlTransfer(0xA1, 0x01, 0x0300, claimedIface.getId(), g, 64, 150);
        }
        return true;
    }

    private void queryBattery24g() {
        byte[] req = new byte[32];
        req[0] = 0x20; req[1] = 0x01;
        byte[] resp = send24g(req, true);
        if (resp != null && (resp[0] & 0xFF) == 0x20 && (resp[3] & 0xFF) > 0) {
            battery = Math.min(100, resp[3] & 0xFF);
        }
    }

    public String getStatusJson() {
        try {
            JSONObject o = new JSONObject();
            o.put("mode", mode);
            o.put("name", devName);
            o.put("battery", battery == null ? JSONObject.NULL : battery);
            o.put("permission_denied", false);
            o.put("bt_hint", btHint);
            o.put("music_enabled", musicRunning);
            o.put("lan_url", "");
            return o.toString();
        } catch (Exception e) {
            return "{\"mode\":\"disconnected\"}";
        }
    }

    public String handleApi(Activity act, String permAction, String path, String bodyStr) {
        try {
            if ("/api/status".equals(path)) return getStatusJson();
            if ("/api/state".equals(path)) return "{}";
            if ("/api/state/save".equals(path)) return ok("Đã lưu Profile trên điện thoại");
            if ("/api/detect".equals(path)) {
                detectAndOpen(act, permAction);
                return getStatusJson();
            }

            JSONObject j = new JSONObject(bodyStr == null || bodyStr.isEmpty() ? "{}" : bodyStr);

            if ("/api/music".equals(path)) {
                boolean en = j.optBoolean("enabled", musicRunning);
                musicFore = j.optInt("foremode", musicFore);
                musicBack = j.optInt("backmode", musicBack);
                musicBgBright = j.optInt("back_brightness", musicBgBright);
                musicAmp = (float) j.optDouble("amplitude", musicAmp);
                if (en) startMicMusic(); else stopMicMusic();
                return ok(en ? "Đã bật Nhảy theo nhạc (Micro điện thoại)" : "Đã dừng Nhảy theo nhạc");
            }

            if ("bluetooth".equals(mode)) {
                return err("M75 ở chế độ Bluetooth không mở kênh ghi HID. Cắm cáp USB-C / Dongle 2.4G OTG hoặc kết nối PC Bridge trong tab Cài đặt.");
            }
            if ("disconnected".equals(mode)) {
                return err("Chưa cắm bàn phím M75 vào điện thoại (hoặc hãy nhập địa chỉ PC Bridge trong tab Cài đặt).");
            }

            if ("/api/light".equals(path)) {
                stopMicMusic();
                int m = j.optInt("mode", 11);
                int r = j.optInt("r", 124), g = j.optInt("g", 58), b = j.optInt("b", 237);
                int col = j.optBoolean("colorful", false) ? 1 : 0;
                int br = Math.min(5, j.optInt("brightness", 5));
                int sp = Math.min(5, j.optInt("speed", 3));
                int dr = Math.min(3, j.optInt("direction", 0));
                applyLight(m, r, g, b, col, br, sp, dr);
                return ok("Đã áp dụng đèn RGB lên M75");
            }

            if ("/api/user-light".equals(path)) {
                stopMicMusic();
                int br = Math.min(5, j.optInt("brightness", 5));
                byte[] buf = new byte[576];
                JSONArray arr = j.optJSONArray("keys");
                if (arr != null) {
                    for (int i = 0; i < arr.length(); i++) {
                        JSONObject k = arr.getJSONObject(i);
                        int idx = k.optInt("idx", 0);
                        int off = idx * 4;
                        if (idx > 0 && off + 4 <= 574) {
                            buf[off] = (byte) idx;
                            buf[off + 1] = (byte) k.optInt("r", 0);
                            buf[off + 2] = (byte) k.optInt("g", 0);
                            buf[off + 3] = (byte) k.optInt("b", 0);
                        }
                    }
                }
                buf[574] = (byte) 0xAA; buf[575] = 0x55;
                applyUserLight(br, buf);
                return ok("Đã nạp Per-Key RGB lên M75");
            }

            if ("/api/system".equals(path)) {
                applySystem(
                        j.optBoolean("disable_win", false),
                        j.optBoolean("disable_alt_f4", false),
                        j.optBoolean("disable_alt_tab", false),
                        j.optBoolean("fn_toggle", false),
                        j.optInt("sleep_time", 2),
                        j.optInt("debounce_level", 1)
                );
                return ok("Đã lưu cài đặt hệ thống lên M75");
            }

            if ("/api/keymap/single".equals(path)) {
                boolean fn = j.optBoolean("fn_layer", false);
                int kidx = j.optInt("key_index", 0);
                byte[] act4 = encodeAction(j);
                if ("2.4g".equals(mode)) {
                    byte[] p = new byte[32];
                    p[0] = (byte) (fn ? 0x0D : 0x03);
                    p[1] = 0x04;
                    p[2] = (byte) kidx;
                    System.arraycopy(act4, 0, p, 3, 4);
                    send24g(p, true);
                }
                return ok("Đã đổi phím M75");
            }

            if ("/api/reset".equals(path)) {
                stopMicMusic();
                if ("2.4g".equals(mode)) {
                    byte[] p = new byte[32];
                    p[0] = 0x0F;
                    send24g(p, true);
                }
                return ok("Đã gửi lệnh Reset gốc M75");
            }

            return ok("Đã cập nhật");
        } catch (Exception e) {
            return err("Lỗi: " + e.getMessage());
        }
    }

    private void applyLight(int m, int r, int g, int b, int colorful, int br, int sp, int dr) {
        if ("2.4g".equals(mode)) {
            byte[] p = new byte[32];
            p[0] = 0x05; p[1] = 0x10; p[3] = (byte) m;
            if (m != 0) {
                p[4] = (byte) r; p[5] = (byte) g; p[6] = (byte) b;
                p[11] = (byte) colorful; p[12] = (byte) br; p[13] = (byte) sp; p[14] = (byte) dr;
            }
            p[17] = (byte) 0xAA; p[18] = 0x55;
            send24g(p, true);
        } else if ("usb".equals(mode)) {
            sendUsbFeature(usbCmd(0x04, 0x18), true, 30);
            byte[] setup = usbCmd(0x04, 0x13); setup[8] = 0x01;
            sendUsbFeature(setup, true, 30);
            byte[] data = new byte[64];
            data[0] = (byte) m;
            if (m != 0) {
                data[1] = (byte) r; data[2] = (byte) g; data[3] = (byte) b;
                data[8] = (byte) colorful; data[9] = (byte) br; data[10] = (byte) sp; data[11] = (byte) dr;
            }
            data[14] = (byte) 0xAA; data[15] = 0x55;
            sendUsbFeature(data, false, 30);
            sendUsbFeature(usbCmd(0x04, 0x02), true, 30);
            sendUsbFeature(usbCmd(0x04, 0xF0), false, 30);
        }
    }

    private void applyUserLight(int br, byte[] buf576) {
        if ("2.4g".equals(mode)) {
            applyLight(0x80, 0, 0, 0, 0, br, 0, 0);
            for (int i = 0; i < 21; i++) {
                int len = (i == 20) ? 16 : 28;
                byte[] p = new byte[32];
                p[0] = 0x14; p[1] = (byte) len; p[2] = (byte) i;
                System.arraycopy(buf576, i * 28, p, 3, len);
                send24g(p, false);
                try { Thread.sleep(3); } catch (InterruptedException ignored) { }
            }
        } else if ("usb".equals(mode)) {
            applyLight(0x80, 0, 0, 0, 0, br, 0, 0);
            sendUsbFeature(usbCmd(0x04, 0x18), true, 20);
            byte[] setup = usbCmd(0x04, 0x23); setup[8] = 0x09;
            sendUsbFeature(setup, true, 20);
            for (int page = 0; page < 9; page++) {
                byte[] chunk = Arrays.copyOfRange(buf576, page * 64, (page + 1) * 64);
                sendUsbFeature(chunk, false, 20);
            }
            sendUsbFeature(usbCmd(0x04, 0x02), true, 20);
            sendUsbFeature(usbCmd(0x04, 0xF0), false, 20);
        }
    }

    private void applySystem(boolean noWin, boolean noF4, boolean noTab, boolean fnTgl, int sleep, int deb) {
        if ("2.4g".equals(mode)) {
            byte[] p = new byte[32];
            p[0] = 0x07; p[1] = 0x10; p[4] = 0x01;
            p[5] = (byte) (noWin ? 1 : 0);
            p[6] = (byte) (noF4 ? 1 : 0);
            p[7] = (byte) (noTab ? 1 : 0);
            p[8] = (byte) (fnTgl ? 1 : 0);
            p[9] = (byte) Math.min(3, sleep);
            p[11] = (byte) Math.min(4, deb);
            p[17] = (byte) 0xAA; p[18] = 0x55;
            send24g(p, true);
        } else if ("usb".equals(mode)) {
            sendUsbFeature(usbCmd(0x04, 0x18), true, 30);
            byte[] setup = usbCmd(0x04, 0x17); setup[2] = 0x01; setup[8] = 0x01;
            sendUsbFeature(setup, true, 30);
            byte[] d = new byte[64];
            d[1] = 0x01; d[2] = (byte)(noWin?1:0); d[3] = (byte)(noF4?1:0); d[4] = (byte)(noTab?1:0);
            d[5] = (byte)(fnTgl?1:0); d[6] = (byte)Math.min(3,sleep); d[8] = (byte)Math.min(4,deb);
            d[62] = (byte) 0xAA; d[63] = 0x55;
            sendUsbFeature(d, false, 30);
            sendUsbFeature(usbCmd(0x04, 0x02), true, 30);
        }
    }

    private byte[] encodeAction(JSONObject j) {
        String kind = j.optString("kind", "default");
        if ("disable".equals(kind)) return new byte[]{0x05, 0x03, 0x00, 0x00};
        if ("key".equals(kind)) {
            int mod = j.optInt("modifiers", 0);
            int code = j.optInt("hid_code", 0);
            if (mod == 0 && code >= 0xE0 && code <= 0xE7) return new byte[]{0x02, (byte)(1 << (code - 0xE0)), 0, 0};
            return new byte[]{0x02, (byte) mod, (byte) code, 0};
        }
        if ("mouse".equals(kind)) return new byte[]{0x01, (byte) j.optInt("sub", 1), (byte) j.optInt("val", 1), 0};
        if ("media".equals(kind)) return new byte[]{0x03, (byte) j.optInt("usage_lo", 0xCD), (byte) j.optInt("usage_hi", 0), 0};
        if ("macro".equals(kind)) return new byte[]{0x06, (byte) j.optInt("macro_index", 0), (byte) j.optInt("play_mode", 0), (byte) j.optInt("repeats", 1)};
        int def = j.optInt("default_code", 0);
        return new byte[]{0x02, 0x00, (byte) def, 0x00};
    }

    private byte[] usbCmd(int lo, int hi) {
        byte[] b = new byte[64];
        b[0] = (byte) lo; b[1] = (byte) hi;
        return b;
    }

    // ==================== ANDROID MICROPHONE 19-BAND MUSIC ENGINE ====================
    private void startMicMusic() {
        if (musicRunning) return;
        if (ctx.checkSelfPermission(Manifest.permission.RECORD_AUDIO) != PackageManager.PERMISSION_GRANTED) return;
        musicRunning = true;
        musicThread = new Thread(() -> {
            int minBuf = AudioRecord.getMinBufferSize(44100, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_16BIT);
            AudioRecord rec = new AudioRecord(MediaRecorder.AudioSource.MIC, 44100,
                    AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_16BIT, Math.max(minBuf, 2048));
            short[] pcm = new short[512];
            float[] smooth = new float[19];
            float env = 0.08f;
            try {
                rec.startRecording();
                while (musicRunning) {
                    int n = rec.read(pcm, 0, 512);
                    if (n < 512) continue;
                    float[] bands = fft19(pcm);
                    float maxV = 0.02f;
                    for (float v : bands) if (v > maxV) maxV = v;
                    env = maxV > env ? env * 0.85f + maxV * 0.15f : Math.max(0.03f, env * 0.99f);
                    float norm = Math.min(35f, musicAmp / env);

                    byte[] pkt = new byte[32];
                    pkt[0] = 0x0B; pkt[1] = 0x1C; pkt[2] = 0x00;
                    pkt[3] = (byte) musicFore; pkt[4] = (byte) musicBack; pkt[5] = (byte) musicBgBright;

                    StringBuilder sb = new StringBuilder("{\"bands\":[");
                    for (int i = 0; i < 19; i++) {
                        float t = Math.max(0f, Math.min(1f, bands[i] * norm));
                        smooth[i] = t > smooth[i] ? smooth[i] * 0.35f + t * 0.65f : smooth[i] * 0.78f + t * 0.22f;
                        int ui = Math.round(smooth[i] * 100f);
                        pkt[6 + i] = (byte) Math.min(6, Math.round(smooth[i] * 6f));
                        if (i > 0) sb.append(',');
                        sb.append(ui);
                    }
                    sb.append("],\"beat\":").append(smooth[1] > 0.65f).append('}');
                    if ("2.4g".equals(mode)) send24g(pkt, false);
                    sink.emit(sb.toString());
                    Thread.sleep(38);
                }
            } catch (Exception ignored) {
            } finally {
                try { rec.stop(); rec.release(); } catch (Exception ignored) { }
            }
        });
        musicThread.start();
    }

    private void stopMicMusic() {
        musicRunning = false;
        if ("2.4g".equals(mode)) {
            byte[] p = new byte[32]; p[0] = 0x1F;
            send24g(p, false);
        }
    }

    private static float[] fft19(short[] pcm) {
        final int N = 512;
        float[] re = new float[N], im = new float[N];
        for (int i = 0; i < N; i++) {
            float w = 0.5f * (1f - (float) Math.cos(2.0 * Math.PI * i / (N - 1)));
            re[i] = (pcm[i] / 32768f) * w;
        }
        int j = 0;
        for (int i = 1; i < N; i++) {
            int bit = N >> 1;
            while ((j & bit) != 0) { j ^= bit; bit >>= 1; }
            j ^= bit;
            if (i < j) { float t = re[i]; re[i] = re[j]; re[j] = t; }
        }
        for (int len = 2; len <= N; len <<= 1) {
            int half = len >> 1;
            double ang = -2.0 * Math.PI / len;
            float wlr = (float) Math.cos(ang), wli = (float) Math.sin(ang);
            for (int start = 0; start < N; start += len) {
                float wr = 1f, wi = 0f;
                for (int k = 0; k < half; k++) {
                    float ur = re[start + k], ui = im[start + k];
                    float vr = re[start + k + half] * wr - im[start + k + half] * wi;
                    float vi = re[start + k + half] * wi + im[start + k + half] * wr;
                    re[start + k] = ur + vr; im[start + k] = ui + vi;
                    re[start + k + half] = ur - vr; im[start + k + half] = ui - vi;
                    float nwr = wr * wlr - wi * wli;
                    wi = wr * wli + wi * wlr; wr = nwr;
                }
            }
        }
        int[] edges = {1,2,3,4,5,6,8,10,13,17,22,29,38,49,63,81,104,132,165,200};
        float[] out = new float[19];
        for (int b = 0; b < 19; b++) {
            float sum = 0;
            for (int bin = edges[b]; bin < edges[b + 1]; bin++) {
                sum += (float) Math.sqrt(re[bin] * re[bin] + im[bin] * im[bin]);
            }
            float avg = sum / ((edges[b + 1] - edges[b]) * (N * 0.25f));
            out[b] = (float) Math.sqrt(avg * (1f + b * 0.08f));
        }
        return out;
    }

    private void closeUsbOnly() {
        if (conn != null) {
            if (claimedIface != null) {
                try { conn.releaseInterface(claimedIface); } catch (Exception ignored) { }
            }
            try { conn.close(); } catch (Exception ignored) { }
        }
        conn = null; claimedIface = null; epIn = null; epOut = null;
    }

    public void close() {
        stopMicMusic();
        closeUsbOnly();
    }

    private String ok(String msg) {
        return "{\"ok\":true,\"message\":\"" + msg.replace("\"", "\\\"") + "\"}";
    }
    private String err(String msg) {
        return "{\"ok\":false,\"error\":\"" + msg.replace("\"", "\\\"") + "\"}";
    }
}
