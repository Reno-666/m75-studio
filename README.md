# M75 Studio — Điều khiển bàn phím XINMENG M75 trên Linux & Điện thoại

**M75 Studio** là phần mềm nguồn mở thay thế hoàn toàn trình điều khiển Windows gốc (`M75_keyboard_Driver`) cho bàn phím cơ **XINMENG M75**, được xây dựng bằng cách dịch ngược 100% giao thức HID gốc và bổ sung hàng loạt tính năng **Pro Studio** thường chỉ có trên các dòng bàn phím flagship cao cấp.

- **Linux Native (AppImage ~1 MB / Binary ~687 KB)**: Viết bằng Rust thuần (0 external crates), khởi động tức thì, cửa sổ GTK3/WebKit2GTK mượt mà, tự động cài đặt quyền `udev`.
- **Android Native (APK ~57 KB)** & **Mobile PWA (Android / iOS)**: Hỗ trợ cắm trực tiếp bàn phím/dongle qua cáp **USB-C OTG**, đọc pin **Bluetooth**, thu âm Micro nhảy theo nhạc, và điều khiển không dây qua **LAN QR Bridge**.

---

## Cài đặt siêu nhanh trên Linux (1 dòng lệnh)

```bash
curl -fsSL https://raw.githubusercontent.com/Reno-666/m75-studio/main/install.sh | bash
```

Lệnh trên sẽ tự động:
1. Tải `M75-Studio-x86_64.AppImage` mới nhất từ GitHub Releases (tự fallback sang biên dịch từ mã nguồn nếu dùng kiến trúc khác).
2. Cài lệnh `m75-studio` vào `~/.local/bin/` (tự động xử lý môi trường không có `libfuse2`) và tạo biểu tượng **M75 Studio** trong Menu ứng dụng.
3. Cài đặt quy tắc `udev` (`/etc/udev/rules.d/70-xinmeng-m75.rules`) để nhận bàn phím M75 cả chế độ **USB có dây** và **2.4GHz Dongle** mà không cần chạy `sudo`.

> **Gỡ cài đặt:** `curl -fsSL https://raw.githubusercontent.com/Reno-666/m75-studio/main/install.sh | bash -s -- --uninstall`

### Chạy trực tiếp bằng AppImage (không cần cài)

Tải **`M75-Studio-x86_64.AppImage`** tại trang [GitHub Releases](https://github.com/Reno-666/m75-studio/releases/latest), sau đó:

```bash
chmod +x M75-Studio-x86_64.AppImage
./M75-Studio-x86_64.AppImage --install-udev   # Chỉ cần chạy 1 lần đầu để cấp quyền HID
./M75-Studio-x86_64.AppImage
```

---

## Cài đặt trên Điện thoại (Android & iOS)

### Cách 1: Cài ứng dụng Android Native APK (Khuyên dùng cho Android)
1. Tải **`M75-Studio-Android.apk`** từ [GitHub Releases](https://github.com/Reno-666/m75-studio/releases/latest) và cài đặt.
2. **Cắm trực tiếp qua USB-C OTG**: Cắm dây USB-C của M75 hoặc đầu thu **2.4GHz Dongle** vào cổng USB-C điện thoại, nhấn **Cho phép** quyền USB — bạn có thể đổi màu LED, nạp Per-Key, đổi phím, nạp Macro, bật Nhảy theo nhạc bằng Micro điện thoại mà **không cần máy tính**!
3. **Điều khiển không dây qua Wi-Fi (PC LAN Bridge)**: Nhập địa chỉ LAN hoặc quét mã QR hiển thị trên app Linux để điều khiển bàn phím đang cắm trên PC từ xa.

### Cách 2: Mobile PWA không cần cài (iPhone / iPad / Android)
1. Mở **M75 Studio** trên máy Linux.
2. Vào tab **Cài đặt & Điện thoại** (hoặc bấm nút **QR** trên thanh tiêu đề).
3. Dùng camera điện thoại quét mã QR → Giao diện Mobile tự mở đầy đủ tính năng và có thể chọn *"Thêm vào màn hình chính"*.

---

## Hỗ trợ 3 chế độ kết nối (USB / 2.4GHz / Bluetooth)

| Chế độ kết nối | VID:PID | Nhận diện & % Pin | Chỉnh LED / Per-Key / Nhảy theo nhạc / Keymap / Macro / Cài đặt |
| :--- | :---: | :---: | :---: |
| **USB có dây (Wired)** | `0C45:8006` | Tự động | Đầy đủ 100% (bao gồm Real-time Per-Key không hao bộ nhớ Flash) |
| **2.4GHz Wireless Dongle** | `05AC:024F` | Tự động + Đọc % Pin live | Đầy đủ 100% (giao thức gói 33 byte chuẩn checksum) |
| **Bluetooth (BT 3.0/5.0)** | — | Tự động nhận diện + Đọc % Pin (Linux BlueZ / Android BT) | Firmware gốc XINMENG M75 **không mở kênh ghi HID qua Bluetooth** (giống hệt thông báo trên app Windows gốc). Dùng **PC LAN Bridge** hoặc chuyển gạt sang 2.4G/USB khi cần nạp cấu hình. |

---

## Tính năng đầy đủ & nâng cấp Pro Studio

### 1. Toàn bộ tính năng của phần mềm Windows gốc
- **20 hiệu ứng LED RGB tích hợp** (Sóng cầu vồng, Hô hấp, Sáng tĩnh, Gợn sóng khi gõ, Mưa sao băng, Xoáy Neon, Phản hồi hàng ngang...) với đầy đủ Độ sáng (0–5), Tốc độ (1–5), Hướng chạy, Màu đơn sắc / Đa sắc (Colorful).
- **Per-Key User Lighting (Tô màu từng phím)**: Bàn phím mô phỏng 3D trực quan đủ **81 phím + núm xoay**, hỗ trợ vẽ chọn phím, chọn theo vùng (WASD, hàng số, mũi tên, phím chức năng) và nạp thẳng lên bộ nhớ M75.
- **Nhảy theo nhạc (Music Rhythm)**: Thu âm trực tiếp âm thanh hệ thống Linux (`PipeWire` / `PulseAudio` monitor) hoặc Micro (trên Linux & Android), phân tích phổ **FFT 19 băng tần** kèm AGC tự cân bằng âm lượng, tùy chỉnh màu cột sóng, màu nền và độ nhạy.
- **Đổi phím (Key Remap) 2 tầng (Top Layer & Fn Layer)**: Gán lại phím đơn, tổ hợp phím (Ctrl/Shift/Alt/Win + phím), phím Multimedia, hành động Chuột, vô hiệu hóa phím hoặc gán Macro.
- **Trình quản lý & ghi Macro**: Ghi lại chuỗi nhấn/nhả phím kèm độ trễ chính xác từng mili-giây và nạp thẳng vào bộ nhớ Flash của bàn phím.
- **Cài đặt hệ thống & Bảo trì**: Khóa phím Win, chặn Alt+F4, chặn Alt+Tab, đổi chế độ Fn Toggle, thời gian tự ngủ (Sleep Time), **Debounce Level 1–5** (giảm độ trễ nhấn phím) và **Khôi phục cài đặt gốc (Factory Reset)**.

### 2. Tính năng Pro Studio & Live Studio FX độc quyền
- **12 Hiệu ứng Hoạt Ảnh Live Studio FX (2.4GHz & USB)**: Nổi bật với **Nhịp tim Tím → Trái Tim Đỏ (ECG Heartbeat)**, Bắc Cực Quang, Mưa Ma Trận, Lửa Trại, Pháo Hoa Đêm, Mưa Sao Băng, Sóng Quét Cyberpunk, Vòng Xoáy Thiên Hà, Giọt Nước Đại Dương, Hoa Anh Đào Rơi, Siêu Xe Hyper Strobe, và Cầu Vồng Lăng Kính 3D (kèm nút lưu cứng hình Trái tim vào bộ nhớ phím).
- **Mở khóa LED Viền 2 Bên (Side Light Bar)**: Điều khiển trực tiếp 2 dải đèn chạy dọc 2 bên hông bàn phím M75 với 10 chế độ chuẩn firmware (tính năng ẩn ngay cả app Windows cũng ẩn đi).
- **Tăng cường độ chói tối đa (Luminance Boost)**: Tối ưu đỉnh cường độ RGB lên mức 255 ở trần PWM phần cứng 5/5.
- **9 Preset Per-Key 1 chạm**: Nhịp tim Tím-Đỏ, Cyberpunk 2077, FPS Pro WASD, MOBA QWER, Synthwave Sunset, Sakura Blossom, Matrix Code, Dev IDE Shortcuts, Nordic Ice.
- **Ambilight — Đồng bộ màu màn hình**: Lấy mẫu màu màn hình X11 theo lưới `15×6` theo thời gian thực và chiếu đồng bộ lên từng phím M75 (hỗ trợ chỉnh độ bão hòa & độ sáng).
- **WPM Reactive Glow**: Màu đèn bàn phím tự chuyển đổi theo tốc độ gõ thực tế của bạn (từ xanh dịu → tím → đỏ rực khi đạt tốc độ cao).
- **Smart App Auto-Profile**: Tự động phát hiện cửa sổ đang mở trên Linux (`xdotool` / `hyprctl`) để tự chuyển preset LED theo từng ứng dụng (ví dụ: mở VS Code → Dev IDE, mở CS2/Valorant → FPS Pro).
- **Smart Battery Guardian**: Tự động giảm độ sáng LED và cảnh báo khi pin chế độ 2.4G xuống dưới ngưỡng bạn cài đặt (mặc định 20%) để kéo dài thời lượng pin.
- **Phòng thử phím chuyên sâu (Live Key Tester)**: Kiểm tra toàn bộ 81 phím, đo **NKRO** (số phím nhấn đồng thời), phát hiện **lỗi Double-Click / Switch Chatter** (< 35ms), đo **WPM** và vẽ **Bản đồ nhiệt (Heatmap)** tần suất bấm.
- **Import / Export JSON & QR Code Offline**: Sao lưu/chia sẻ toàn bộ profile cấu hình ra tệp JSON; sinh mã QR hoàn toàn cục bộ không gửi dữ liệu ra ngoài.

---

## Tham số dòng lệnh (CLI)

```bash
m75-studio --help          # Xem hướng dẫn
m75-studio --port 17575    # Chọn cổng HTTP/SSE (mặc định 17575)
m75-studio --headless      # Chỉ chạy nền làm máy chủ LAN Bridge (không mở cửa sổ)
m75-studio --browser       # Mở bằng trình duyệt mặc định thay vì cửa sổ GTK/WebKit
m75-studio --local-only    # Chỉ lắng nghe 127.0.0.1 (tắt truy cập từ điện thoại trong LAN)
```

---

## Tự biên dịch từ mã nguồn

Yêu cầu: Rust (`rustc` + `cargo`), không cần cài bất kỳ crate bên ngoài nào.

```bash
git clone https://github.com/Reno-666/m75-studio.git
cd m75-studio

# Chạy unit test & biên dịch binary Linux (~687 KB)
cargo test
cargo build --release

# Cài udev rules & chạy thử
bash packaging/install-udev.sh
./target/release/m75-studio
```

Đóng gói thủ công:
- **Linux AppImage**: `bash scripts/build-appimage.sh` (yêu cầu `appimagetool` và `squashfs-tools`).
- **Android APK**: `bash scripts/build-apk.sh` (yêu cầu Android SDK `build-tools` + `android.jar` và JDK 11+, không cần Gradle).

Chi tiết giao thức HID đã dịch ngược được tài liệu hóa đầy đủ tại [docs/PROTOCOL.md](docs/PROTOCOL.md).
