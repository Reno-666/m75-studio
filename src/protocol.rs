// Bộ mã hóa gói tin HID XINMENG M75 (USB Wired 0C45:8006 + 2.4GHz Dongle 05AC:024F)
// Mọi byte đều đối chiếu 1:1 với DeviceDriver.exe gốc.

use crate::keymap_data::M75_KEYS;

pub const USB_VID: u16 = 0x0C45;
pub const USB_PID: u16 = 0x8006;
pub const DONGLE_VID: u16 = 0x05AC;
pub const DONGLE_PID: u16 = 0x024F;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnMode {
    Disconnected,
    UsbWired,
    Wireless24G,
    Bluetooth,
}

impl ConnMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            ConnMode::Disconnected => "disconnected",
            ConnMode::UsbWired => "usb",
            ConnMode::Wireless24G => "2.4g",
            ConnMode::Bluetooth => "bluetooth",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct LightConfig {
    pub mode: u8,       // 0 = Off, 1..19 = built-in effects, 0x80 = User Per-Key
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub colorful: bool,
    pub brightness: u8, // 0..5
    pub speed: u8,      // 0..5
    pub direction: u8,  // 0..3
}

#[derive(Clone, Copy, Debug)]
pub struct SystemConfig {
    pub disable_win: bool,
    pub disable_alt_f4: bool,
    pub disable_alt_tab: bool,
    pub fn_toggle: bool,    // false = Momentary, true = Toggle
    pub sleep_time: u8,     // 0=NoSleep, 1=1min, 2=5min, 3=30min
    pub debounce_level: u8, // 0..4 (Level 1..5)
}

#[derive(Clone, Debug)]
pub enum KeyAction {
    Default(u8),
    Disable,
    Key { modifiers: u8, hid_code: u8 },
    Mouse { sub: u8, val: u8 },
    Media { usage_lo: u8, usage_hi: u8 },
    Macro { index: u8, mode: u8, repeats: u8 },
}

impl KeyAction {
    pub fn encode(&self) -> [u8; 4] {
        match *self {
            KeyAction::Default(code) => {
                if (0xE0..=0xE7).contains(&code) {
                    [0x02, 1u8 << (code - 0xE0), 0x00, 0x00]
                } else {
                    [0x02, 0x00, code, 0x00]
                }
            }
            KeyAction::Disable => [0x05, 0x03, 0x00, 0x00],
            KeyAction::Key { modifiers, hid_code } => {
                if modifiers == 0 && (0xE0..=0xE7).contains(&hid_code) {
                    [0x02, 1u8 << (hid_code - 0xE0), 0x00, 0x00]
                } else {
                    [0x02, modifiers, hid_code, 0x00]
                }
            }
            KeyAction::Mouse { sub, val } => [0x01, sub, val, 0x00],
            KeyAction::Media { usage_lo, usage_hi } => [0x03, usage_lo, usage_hi, 0x00],
            KeyAction::Macro { index, mode, repeats } => [0x06, index, mode, repeats],
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct MacroStep {
    pub kind: u8,     // 0=KeyDown, 1=KeyUp, 2=MouseDown, 3=MouseUp
    pub code: u8,     // HID usage or mouse bit (1=L, 2=R, 4=M)
    pub delay_ms: u16,
}

/// Đóng gói 1 frame 33 bytes (Report ID 0x00 + 31B payload + checksum byte 32) cho 2.4GHz Dongle.
pub fn finalize_24g(mut pkt: [u8; 33]) -> [u8; 33] {
    pkt[0] = 0x00;
    let sum: u32 = pkt[0..32].iter().map(|&b| b as u32).sum();
    pkt[32] = (sum & 0xFF) as u8;
    pkt
}

pub fn pkt_24g_ping() -> [u8; 33] {
    let mut p = [0u8; 33];
    p[1] = 0x02;
    finalize_24g(p)
}

pub fn pkt_24g_battery() -> [u8; 33] {
    let mut p = [0u8; 33];
    p[1] = 0x20;
    p[2] = 0x01;
    finalize_24g(p)
}

pub fn pkt_24g_reset() -> [u8; 33] {
    let mut p = [0u8; 33];
    p[1] = 0x0F;
    finalize_24g(p)
}

pub fn pkt_24g_exit_music() -> [u8; 33] {
    let mut p = [0u8; 33];
    p[1] = 0x1F;
    finalize_24g(p)
}

/// Khuếch đại độ chói RGB giúp đèn LED đạt độ sáng rực rỡ nhất trong giới hạn PWM 5/5 của phần cứng.
pub fn boost_rgb(r: u8, g: u8, b: u8, enabled: bool) -> (u8, u8, u8) {
    if !enabled {
        return (r, g, b);
    }
    let max_c = r.max(g).max(b);
    if max_c == 0 {
        return (0, 0, 0);
    }
    let scale = 255.0 / (max_c as f32);
    let lift = |v: u8| -> u8 {
        let norm = ((v as f32) * scale / 255.0).clamp(0.0, 1.0);
        // Gamma lift 0.78 giúp màu phụ sáng rõ hơn mà không làm bệt sang trắng
        let boosted = norm.powf(0.78) * 255.0;
        boosted.round().clamp(0.0, 255.0) as u8
    };
    (lift(r), lift(g), lift(b))
}

/// Gói 2.4GHz chỉnh LED viền 2 bên sườn (Side Light Bar): mode 0x20..=0x29 (khớp 0x435011)
pub fn pkt_24g_side_light(mode: u8) -> [u8; 33] {
    let mut p = [0u8; 33];
    p[1] = 0x05;
    p[2] = 0x01;
    p[3] = 0x00;
    p[4] = mode.clamp(0x20, 0x29);
    p[18] = 0xAA;
    p[19] = 0x55;
    finalize_24g(p)
}

/// Gói 2.4GHz chuyển sang chế độ User Light (0x80) 1 lần duy nhất trước khi stream khung hình FX
pub fn pkt_24g_user_light_mode(brightness: u8) -> [u8; 33] {
    let mut mode_pkt = [0u8; 33];
    mode_pkt[1] = 0x05;
    mode_pkt[2] = 0x10;
    mode_pkt[3] = 0x00;
    mode_pkt[4] = 0x80;
    mode_pkt[13] = brightness.min(5);
    mode_pkt[18] = 0xAA;
    mode_pkt[19] = 0x55;
    finalize_24g(mode_pkt)
}

/// Chỉ gửi các chunk 0x14 có dữ liệu thay đổi so với khung trước (+ chunk 20 chốt AA 55) để mượt trên 2.4GHz
pub fn pkts_24g_user_light_delta(prev: Option<&[u8; 576]>, next: &[u8; 576]) -> Vec<[u8; 33]> {
    let mut out = Vec::with_capacity(21);
    let mut any_changed = prev.is_none();
    for i in 0..21usize {
        let len = if i == 20 { 16 } else { 28 };
        let start = i * 28;
        let slice = &next[start..start + len];
        let changed = match prev {
            Some(p) => &p[start..start + len] != slice,
            None => true,
        };
        if changed {
            any_changed = true;
        }
        if changed || (i == 20 && any_changed) {
            let mut pkt = [0u8; 33];
            pkt[1] = 0x14;
            pkt[2] = len as u8;
            pkt[3] = i as u8;
            pkt[4..4 + len].copy_from_slice(slice);
            out.push(finalize_24g(pkt));
        }
    }
    out
}

pub fn pkt_24g_light(cfg: LightConfig) -> [u8; 33] {
    let mut p = [0u8; 33];
    p[1] = 0x05;
    p[2] = 0x10;
    p[3] = 0x00;
    p[4] = cfg.mode;
    if cfg.mode != 0 {
        p[5] = cfg.r;
        p[6] = cfg.g;
        p[7] = cfg.b;
        p[12] = if cfg.colorful { 1 } else { 0 };
        p[13] = cfg.brightness.min(5);
        p[14] = cfg.speed.min(5);
        p[15] = cfg.direction.min(3);
    }
    p[18] = 0xAA;
    p[19] = 0x55;
    finalize_24g(p)
}

pub fn pkt_24g_system(cfg: SystemConfig) -> [u8; 33] {
    let mut p = [0u8; 33];
    p[1] = 0x07;
    p[2] = 0x10;
    p[3] = 0x00;
    p[4] = 0x00;
    p[5] = 0x01;
    p[6] = if cfg.disable_win { 1 } else { 0 };
    p[7] = if cfg.disable_alt_f4 { 1 } else { 0 };
    p[8] = if cfg.disable_alt_tab { 1 } else { 0 };
    p[9] = if cfg.fn_toggle { 1 } else { 0 };
    p[10] = cfg.sleep_time.min(3);
    p[12] = cfg.debounce_level.min(4);
    p[18] = 0xAA;
    p[19] = 0x55;
    finalize_24g(p)
}

/// Gói nhạc 2.4GHz: 21 cột chiều cao 0..6 (khớp trực tiếp hàm 0x4330c0)
pub fn pkt_24g_music(foremode: u8, backmode: u8, back_brightness: u8, columns: &[u8; 21]) -> [u8; 33] {
    let mut p = [0u8; 33];
    p[1] = 0x0B;
    p[2] = 0x1C;
    p[3] = 0x00;
    p[4] = foremode;
    p[5] = backmode;
    p[6] = back_brightness.min(5);
    p[7..28].copy_from_slice(columns);
    finalize_24g(p)
}

pub fn pkt_24g_single_key(fn_layer: bool, key_index: u8, action: &KeyAction) -> [u8; 33] {
    let mut p = [0u8; 33];
    p[1] = if fn_layer { 0x0D } else { 0x03 };
    p[2] = 0x04;
    p[3] = key_index;
    let enc = action.encode();
    p[4..8].copy_from_slice(&enc);
    finalize_24g(p)
}

/// Xây dựng buffer 576B cho Per-Key User Lighting (dùng chung cho cả 2.4G và USB)
pub fn build_user_light_buffer(colors: &[(u8, u8, u8, u8)]) -> [u8; 576] {
    let mut buf = [0u8; 576];
    for &(light_idx, r, g, b) in colors {
        let off = (light_idx as usize) * 4;
        if light_idx > 0 && off + 4 <= 574 {
            buf[off] = light_idx;
            buf[off + 1] = r;
            buf[off + 2] = g;
            buf[off + 3] = b;
        }
    }
    buf[574] = 0xAA;
    buf[575] = 0x55;
    buf
}

/// Chuỗi gói 2.4GHz để nạp Per-Key User Lighting (1 gói chọn mode 0x80 + 21 gói dữ liệu 0x14)
pub fn pkts_24g_user_light(brightness: u8, colors: &[(u8, u8, u8, u8)]) -> Vec<[u8; 33]> {
    let mut out = Vec::with_capacity(22);
    let mut mode_pkt = [0u8; 33];
    mode_pkt[1] = 0x05;
    mode_pkt[2] = 0x10;
    mode_pkt[3] = 0x00;
    mode_pkt[4] = 0x80;
    mode_pkt[13] = brightness.min(5);
    mode_pkt[18] = 0xAA;
    mode_pkt[19] = 0x55;
    out.push(finalize_24g(mode_pkt));

    let buf = build_user_light_buffer(colors);
    for i in 0..21usize {
        let len = if i == 20 { 16 } else { 28 };
        let mut p = [0u8; 33];
        p[1] = 0x14;
        p[2] = len as u8;
        p[3] = i as u8;
        p[4..4 + len].copy_from_slice(&buf[i * 28..i * 28 + len]);
        out.push(finalize_24g(p));
    }
    out
}

/// Xây dựng buffer 576B cho Full Layer Keymap (dùng cho cả 2.4G và USB)
pub fn build_keymap_buffer(overrides: &[(u8, KeyAction)]) -> [u8; 576] {
    let mut buf = [0u8; 576];
    for k in M75_KEYS {
        let off = (k.key_index as usize) * 4;
        if off + 4 <= 574 {
            let enc = KeyAction::Default(k.code).encode();
            buf[off..off + 4].copy_from_slice(&enc);
        }
    }
    for (idx, act) in overrides {
        let off = (*idx as usize) * 4;
        if off + 4 <= 574 {
            let enc = act.encode();
            buf[off..off + 4].copy_from_slice(&enc);
        }
    }
    buf[574] = 0xAA;
    buf[575] = 0x55;
    buf
}

pub fn pkts_24g_full_keymap(fn_layer: bool, overrides: &[(u8, KeyAction)]) -> Vec<[u8; 33]> {
    let buf = build_keymap_buffer(overrides);
    let cmd = if fn_layer { 0x12 } else { 0x10 };
    (0..21usize)
        .map(|i| {
            let len = if i == 20 { 16 } else { 28 };
            let mut p = [0u8; 33];
            p[1] = cmd;
            p[2] = len as u8;
            p[3] = i as u8;
            p[4..4 + len].copy_from_slice(&buf[i * 28..i * 28 + len]);
            finalize_24g(p)
        })
        .collect()
}

/// Đóng gói danh sách Macro vào buffer đúng định dạng 0x42e200 của firmware M75
pub fn build_macros_buffer(macros: &[Vec<MacroStep>]) -> Vec<u8> {
    // Tối đa 64 slot macro trong bảng header 256B (4B/slot offset little-endian; 0xFFFFFFFF = trống)
    const SLOTS: usize = 64;
    let mut buf = vec![0u8; SLOTS * 4];
    let mut cursor = SLOTS * 4;

    for slot in 0..SLOTS {
        if slot < macros.len() && !macros[slot].is_empty() {
            let steps = &macros[slot];
            let start_off = cursor as u32;
            buf[slot * 4] = (start_off & 0xFF) as u8;
            buf[slot * 4 + 1] = ((start_off >> 8) & 0xFF) as u8;
            buf[slot * 4 + 2] = 0;
            buf[slot * 4 + 3] = 0;

            // 8 bytes header của macro: [count_lo, count_hi, 0,0,0,0,0,0]
            let hdr_pos = buf.len();
            buf.extend_from_slice(&[0u8; 8]);
            let mut rec_count: u16 = 0;

            for st in steps {
                let flag = match st.kind {
                    0 => 0xB0, // Key Down
                    1 => 0x30, // Key Up
                    2 => 0x90, // Mouse Down
                    _ => 0x10, // Mouse Up
                };
                buf.extend_from_slice(&[0x00, 0x00, st.code, flag]);
                rec_count = rec_count.saturating_add(1);

                let d = st.delay_ms.max(10);
                buf.extend_from_slice(&[(d & 0xFF) as u8, ((d >> 8) & 0xFF) as u8, 0x00, 0x50]);
                rec_count = rec_count.saturating_add(1);
            }
            buf[hdr_pos] = (rec_count & 0xFF) as u8;
            buf[hdr_pos + 1] = ((rec_count >> 8) & 0xFF) as u8;
            cursor = buf.len();
        } else {
            buf[slot * 4..slot * 4 + 4].copy_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF]);
        }
    }
    // Đệm chẵn 28 bytes + kết thúc 0xAA 0x55
    let rem = (buf.len() + 2) % 28;
    if rem != 0 {
        buf.resize(buf.len() + (28 - rem), 0);
    }
    buf.push(0xAA);
    buf.push(0x55);
    buf
}

pub fn pkts_24g_macros(macros: &[Vec<MacroStep>]) -> Vec<[u8; 33]> {
    let raw = build_macros_buffer(macros);
    let total = (raw.len() + 27) / 28;
    (0..total)
        .map(|i| {
            let start = i * 28;
            let len = (raw.len() - start).min(28);
            let mut p = [0u8; 33];
            p[1] = 0x09;
            p[2] = len as u8;
            p[3] = i as u8;
            p[4..4 + len].copy_from_slice(&raw[start..start + len]);
            finalize_24g(p)
        })
        .collect()
}

// ==================== USB WIRED (0C45:8006, 65-byte Feature Reports) ====================

pub fn usb_feat(cmd_lo: u8, cmd_hi: u8) -> [u8; 65] {
    let mut p = [0u8; 65];
    p[0] = 0x00; // Report ID
    p[1] = cmd_lo;
    p[2] = cmd_hi;
    p
}

pub fn usb_light_sequence(cfg: LightConfig) -> Vec<([u8; 65], bool)> {
    let mut setup = usb_feat(0x04, 0x13);
    setup[9] = 0x01; // offset [8] sau Report ID

    let mut data = [0u8; 65];
    data[1] = cfg.mode;
    if cfg.mode != 0 {
        data[2] = cfg.r;
        data[3] = cfg.g;
        data[4] = cfg.b;
        data[9] = if cfg.colorful { 1 } else { 0 };
        data[10] = cfg.brightness.min(5);
        data[11] = cfg.speed.min(5);
        data[12] = cfg.direction.min(3);
    }
    data[15] = 0xAA;
    data[16] = 0x55;

    vec![
        (usb_feat(0x04, 0x18), true),
        (setup, true),
        (data, false),
        (usb_feat(0x04, 0x02), true),
        (usb_feat(0x04, 0xF0), false),
    ]
}

pub fn usb_system_sequence(cfg: SystemConfig) -> Vec<([u8; 65], bool)> {
    let mut setup = usb_feat(0x04, 0x17);
    setup[3] = 0x01;
    setup[9] = 0x01;

    let mut data = [0u8; 65];
    data[1] = 0x00;
    data[2] = 0x01;
    data[3] = if cfg.disable_win { 1 } else { 0 };
    data[4] = if cfg.disable_alt_f4 { 1 } else { 0 };
    data[5] = if cfg.disable_alt_tab { 1 } else { 0 };
    data[6] = if cfg.fn_toggle { 1 } else { 0 };
    data[7] = cfg.sleep_time.min(3);
    data[9] = cfg.debounce_level.min(4);
    data[63] = 0xAA;
    data[64] = 0x55;

    vec![
        (usb_feat(0x04, 0x18), true),
        (setup, true),
        (data, false),
        (usb_feat(0x04, 0x02), true),
    ]
}

/// Gói Real-time Per-Key RGB trên USB (512B = 8 gói 64B, KHÔNG ghi flash -> 30+ FPS an toàn!)
pub fn usb_realtime_rgb_sequence(colors: &[(u8, u8, u8, u8)]) -> Vec<[u8; 65]> {
    let mut out = Vec::with_capacity(10);
    let mut hdr = usb_feat(0x04, 0x20);
    hdr[9] = 0x08; // 8 pages * 64B = 512B
    out.push(hdr);

    let mut raw = [0u8; 512];
    for (slot, &(light_idx, r, g, b)) in colors.iter().take(128).enumerate() {
        let off = slot * 4;
        raw[off] = light_idx;
        raw[off + 1] = r;
        raw[off + 2] = g;
        raw[off + 3] = b;
    }
    for page in 0..8 {
        let mut p = [0u8; 65];
        p[1..65].copy_from_slice(&raw[page * 64..(page + 1) * 64]);
        out.push(p);
    }
    out.push(usb_feat(0x04, 0x02));
    out
}

/// Chuỗi gói USB Feature Report chỉnh LED viền 2 bên sườn (khớp disassembly 0x4346b0)
pub fn usb_side_light_sequence(mode: u8) -> Vec<([u8; 65], bool)> {
    let mut setup = usb_feat(0x04, 0x13);
    setup[9] = 0x01;
    let mut data = [0u8; 65];
    data[1] = mode.clamp(0x20, 0x29);
    data[15] = 0xAA;
    data[16] = 0x55;
    vec![
        (usb_feat(0x04, 0x18), true),
        (setup, true),
        (data, false),
        (usb_feat(0x04, 0x02), true),
        (usb_feat(0x04, 0xF0), false),
    ]
}

pub fn usb_user_light_sequence(brightness: u8, colors: &[(u8, u8, u8, u8)]) -> Vec<([u8; 65], bool)> {
    let mut seq = usb_light_sequence(LightConfig {
        mode: 0x80,
        r: 0, g: 0, b: 0,
        colorful: false,
        brightness,
        speed: 0,
        direction: 0,
    });
    let mut setup = usb_feat(0x04, 0x23);
    setup[9] = 0x09; // 9 pages * 64B = 576B
    seq.push((usb_feat(0x04, 0x18), true));
    seq.push((setup, true));

    let buf = build_user_light_buffer(colors);
    for page in 0..9 {
        let mut p = [0u8; 65];
        p[1..65].copy_from_slice(&buf[page * 64..(page + 1) * 64]);
        seq.push((p, false));
    }
    seq.push((usb_feat(0x04, 0x02), true));
    seq.push((usb_feat(0x04, 0xF0), false));
    seq
}

pub fn usb_keymap_sequence(fn_layer: bool, overrides: &[(u8, KeyAction)]) -> Vec<([u8; 65], bool)> {
    let mut setup = usb_feat(0x04, if fn_layer { 0x27 } else { 0x11 });
    setup[9] = 0x09;
    let buf = build_keymap_buffer(overrides);
    let mut seq = vec![(usb_feat(0x04, 0x18), true), (setup, true)];
    for page in 0..9 {
        let mut p = [0u8; 65];
        p[1..65].copy_from_slice(&buf[page * 64..(page + 1) * 64]);
        seq.push((p, false));
    }
    seq.push((usb_feat(0x04, 0x02), true));
    seq.push((usb_feat(0x04, 0xF0), false));
    seq
}

pub fn usb_macros_sequence(macros: &[Vec<MacroStep>]) -> Vec<([u8; 65], bool)> {
    let mut raw = build_macros_buffer(macros);
    let rem = raw.len() % 64;
    if rem != 0 {
        raw.resize(raw.len() + (64 - rem), 0);
    }
    let pages = (raw.len() / 64).min(255) as u8;
    let mut setup = usb_feat(0x04, 0x15);
    setup[9] = pages;
    let mut seq = vec![(usb_feat(0x04, 0x19), true), (setup, true)];
    for page in 0..(pages as usize) {
        let mut p = [0u8; 65];
        p[1..65].copy_from_slice(&raw[page * 64..(page + 1) * 64]);
        seq.push((p, false));
    }
    seq.push((usb_feat(0x04, 0x02), true));
    seq
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_24g_ping_and_battery_checksum() {
        let ping = pkt_24g_ping();
        assert_eq!(ping[0], 0x00);
        assert_eq!(ping[1], 0x02);
        assert_eq!(ping[32], 0x02);

        let bat = pkt_24g_battery();
        assert_eq!(bat[1], 0x20);
        assert_eq!(bat[2], 0x01);
        assert_eq!(bat[32], 0x21);
    }

    #[test]
    fn test_24g_light_packet_matches_binary() {
        let p = pkt_24g_light(LightConfig {
            mode: 11, r: 0x7C, g: 0x3A, b: 0xED,
            colorful: true, brightness: 5, speed: 3, direction: 1,
        });
        assert_eq!(&p[1..8], &[0x05, 0x10, 0x00, 11, 0x7C, 0x3A, 0xED]);
        assert_eq!(p[12], 1);
        assert_eq!(p[13], 5);
        assert_eq!(p[14], 3);
        assert_eq!(p[15], 1);
        assert_eq!(&p[18..20], &[0xAA, 0x55]);
        let expected_sum: u8 = (p[0..32].iter().map(|&x| x as u32).sum::<u32>() & 0xFF) as u8;
        assert_eq!(p[32], expected_sum);
    }

    #[test]
    fn test_24g_user_light_chunking() {
        let pkts = pkts_24g_user_light(5, &[(1, 255, 0, 128), (39, 0, 255, 255)]);
        assert_eq!(pkts.len(), 22);
        assert_eq!(pkts[0][4], 0x80);
        assert_eq!(pkts[1][1], 0x14);
        assert_eq!(pkts[1][2], 28);
        assert_eq!(pkts[21][2], 16);
        // 0xAA 0x55 must land at end of packet 20 (index 21 in vec)
        assert_eq!(pkts[21][4 + 14], 0xAA);
        assert_eq!(pkts[21][4 + 15], 0x55);
    }

    #[test]
    fn test_24g_music_packet() {
        let cols = [6u8; 21];
        let p = pkt_24g_music(1, 2, 3, &cols);
        assert_eq!(&p[1..7], &[0x0B, 0x1C, 0x00, 1, 2, 3]);
        assert_eq!(&p[7..28], &cols);
    }

    #[test]
    fn test_single_key_remap() {
        let p = pkt_24g_single_key(false, 56, &KeyAction::Key { modifiers: 0x01, hid_code: 0x06 });
        assert_eq!(&p[1..8], &[0x03, 0x04, 56, 0x02, 0x01, 0x06, 0x00]);
        let p_fn = pkt_24g_single_key(true, 1, &KeyAction::Media { usage_lo: 0xCD, usage_hi: 0x00 });
        assert_eq!(&p_fn[1..8], &[0x0D, 0x04, 1, 0x03, 0xCD, 0x00, 0x00]);
    }

    #[test]
    fn test_side_light_24g_and_usb() {
        let p = pkt_24g_side_light(0x20);
        assert_eq!(&p[1..5], &[0x05, 0x01, 0x00, 0x20]);
        assert_eq!(&p[18..20], &[0xAA, 0x55]);
        let expected_sum: u8 = (p[0..32].iter().map(|&x| x as u32).sum::<u32>() & 0xFF) as u8;
        assert_eq!(p[32], expected_sum);

        let seq = usb_side_light_sequence(0x28);
        assert_eq!(seq.len(), 5);
        assert_eq!(seq[2].0[1], 0x28);
        assert_eq!(&seq[2].0[15..17], &[0xAA, 0x55]);
    }

    #[test]
    fn test_user_light_delta_and_boost() {
        let b1 = build_user_light_buffer(&[(55, 120, 0, 200)]);
        let b2 = build_user_light_buffer(&[(55, 120, 0, 200), (60, 255, 0, 20)]);
        let pkts = pkts_24g_user_light_delta(Some(&b1), &b2);
        // Chỉ gửi chunk chứa key 60 + chunk 20 (AA 55) => 2 gói thay vì 21!
        assert_eq!(pkts.len(), 2);
        assert_eq!(pkts.last().unwrap()[3], 20);

        let (r, g, b) = boost_rgb(124, 58, 237, true);
        assert_eq!(b, 255);
        assert!(r > 124 && g > 58);
    }
}
