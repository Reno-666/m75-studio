# Đặc tả Giao thức HID — XINMENG M75

Tài liệu được dịch ngược trực tiếp từ trình điều khiển Windows chính hãng `M75_keyboard_Driver-1.0.0.0.exe` (`DeviceDriver.exe`, `config.xml`, `layouts/rgb-keyboard.xml`).

## 1. Nhận diện thiết bị

| Chế độ | VID | PID | Interface | Report | Ghi chú |
|---|---|---|---|---|---|
| USB Có dây | `0x0C45` | `0x8006` | `MI_00` | Feature 65B (`0x00` + 64B) | Hỗ trợ Real-time Per-Key 512B không ghi Flash |
| 2.4GHz Dongle | `0x05AC` | `0x024F` | `MI_03` (`UP 0xFF60`, `U 0x61`) | Out/In 33B (`0x00` + 32B) | Hỗ trợ đầy đủ RGB, Per-Key, Music 21B, Keymap, Macro, Pin |
| Bluetooth | BlueZ HID | — | Input/BAS | Battery Service / UPower | Firmware gốc M75 không mở kênh ghi cấu hình qua BT |

## 2. Giao thức 2.4GHz Wireless (`05AC:024F` MI_03)

- Kích thước gói ghi: 33 bytes (`pkt[0] = 0x00`, `pkt[1..32]` = 31B payload, `pkt[32] = sum(pkt[0..32]) & 0xFF`).
- Phản hồi ACK: đọc 32 bytes từ thiết bị, hợp lệ khi `resp[0] == pkt[1] && resp[1] == pkt[2] && resp[2] == pkt[3]`.

| Lệnh | `pkt[1]` | Cấu trúc payload |
|---|---|---|
| Ping / Wake | `0x02` | `pkt[1]=0x02`, `pkt[32]=0x02` |
| Đọc % Pin | `0x20` | `pkt[1]=0x20, pkt[2]=0x01` → `resp[3]` = phần trăm pin `1..100` |
| Đèn Lighting Mode | `0x05` | `pkt[1..4]=[0x05,0x10,0x00,mode]`, `[5..7]=RGB`, `[12]=colorful`, `[13]=bright(0-5)`, `[14]=speed(0-5)`, `[15]=dir(0-3)`, `[18..19]=AA 55` |
| Per-Key RGB | `0x05` (`0x80`) + `0x14` | Bước 1: `0x05` với `mode=0x80`. Bước 2: buffer 576B (`buf[idx*4]=[idx,R,G,B]`, `buf[574..576]=AA 55`), gửi 21 gói `pkt[1]=0x14, pkt[2]=28 (cuối 16), pkt[3]=0..20` |
| Nhảy theo nhạc | `0x0B` | `pkt[1..3]=[0x0B,0x1C,0x00]`, `[4]=foremode`, `[5]=backmode`, `[6]=back_bright`, `[7..28]=21 cột (0..6)` |
| Thoát Music | `0x1F` | `pkt[1]=0x1F` |
| System Settings | `0x07` | `[1..5]=[0x07,0x10,0x00,0x00,0x01]`, `[6]=noWin`, `[7]=noAltF4`, `[8]=noAltTab`, `[9]=fnToggle`, `[10]=sleep(0-3)`, `[12]=debounce(0-4)`, `[18..19]=AA 55` |
| Đổi 1 phím | `0x03` / `0x0D` | `0x03`=Top, `0x0D`=Fn; `pkt[2]=0x04`, `pkt[3]=key_index`, `pkt[4..8]=action4` |
| Full Keymap | `0x10` / `0x12` | `0x10`=Top, `0x12`=Fn; 576B (`144*4`, kết thúc `AA 55`), gửi 21 gói 28B (cuối 16B) |
| Nạp Macro | `0x09` | Bảng offset + chuỗi sự kiện 4B (`0xB0` keyDn, `0x30` keyUp, `0x90` mDn, `0x10` mUp, `0x50` delay), kết thúc `AA 55`, chia gói 28B |
| Factory Reset | `0x0F` | `pkt[1]=0x0F` |

## 3. Giao thức USB Có dây (`0C45:8006` MI_00)

- Giao tiếp qua HID Feature Report 65 bytes (`0x00` + 64B).
- Trình tự ghi Flash: `04 18` → `04 <cmd>` (số trang tại byte `[8]`) → N gói 64B → `04 02` (Apply) → `04 F0` (Commit).
- Real-time Per-Key RGB (Ambilight / Nhảy theo nhạc / Studio Effects — không ghi Flash):
  - `04 20 00 00 00 00 00 00 08 ...` → 8 gói 64B (`512B`, mỗi phím 4B `[light_index, R, G, B]`) → `04 02`.

## 4. Mã hóa 4-byte Key Action (`action4`)

- Phím thường / Tổ hợp: `[0x02, mod_mask, hid_usage, 0x00]` (nếu phím đơn là modifier `0xE0..0xE7`: `mod_mask = 1 << (code - 0xE0)`, `hid_usage = 0`).
- Tắt phím (Disable): `[0x05, 0x03, 0x00, 0x00]`.
- Chuột: `[0x01, sub, val, 0x00]` (`01 01` Left, `01 02` Right, `01 04` Middle, `01 03` Double, `03 01` ScrollUp, `03 FF` ScrollDown, `01 08` Btn4, `01 10` Btn5).
- Multimedia (Consumer): `[0x03, usage_lo, usage_hi, 0x00]` (`CD 00` Play/Pause, `B7 00` Stop, `B6 00` Prev, `B5 00` Next, `E9 00` Vol+, `EA 00` Vol-, `E2 00` Mute).
- Macro: `[0x06, macro_idx, mode, loop_count]`.
