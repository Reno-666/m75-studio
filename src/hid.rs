// Lớp giao tiếp phần cứng Linux HIDRAW + Bluetooth cho XINMENG M75
// Dùng trực tiếp Linux kernel /dev/hidraw* ioctl (zero external library dependency).

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::io::AsRawFd;
use std::path::Path;
use std::thread;
use std::time::Duration;

use crate::protocol::{
    self, ConnMode, KeyAction, LightConfig, MacroStep, SystemConfig, DONGLE_PID, DONGLE_VID,
    USB_PID, USB_VID,
};

// Linux ioctl constants cho hidraw (x86_64 / aarch64: _IOC_READ=2, _IOC_WRITE=1, 'H'=0x48)
const fn ioc(dir: u64, ty: u64, nr: u64, size: u64) -> u64 {
    (dir << 30) | (size << 16) | (ty << 8) | nr
}
const HIDIOCSFEATURE_65: u64 = ioc(3, b'H' as u64, 0x06, 65);
const HIDIOCGFEATURE_65: u64 = ioc(3, b'H' as u64, 0x07, 65);

#[repr(C)]
struct PollFd {
    fd: i32,
    events: i16,
    revents: i16,
}
const POLLIN: i16 = 0x0001;

extern "C" {
    fn ioctl(fd: i32, request: u64, ...) -> i32;
    fn poll(fds: *mut PollFd, nfds: u64, timeout: i32) -> i32;
}

#[derive(Clone, Debug)]
pub struct DeviceStatus {
    pub mode: ConnMode,
    pub path: String,
    pub name: String,
    pub battery: Option<u8>,
    pub permission_denied: bool,
    pub bt_hint: bool,
    pub last_error: String,
}

impl Default for DeviceStatus {
    fn default() -> Self {
        Self {
            mode: ConnMode::Disconnected,
            path: String::new(),
            name: String::new(),
            battery: None,
            permission_denied: false,
            bt_hint: false,
            last_error: String::new(),
        }
    }
}

pub struct M75Device {
    file: Option<File>,
    pub status: DeviceStatus,
    in_0b_mode: bool,
}

impl M75Device {
    pub fn new() -> Self {
        Self { file: None, status: DeviceStatus::default(), in_0b_mode: false }
    }

    /// Quét /sys/class/hidraw/* để tìm XINMENG M75 theo thứ tự ưu tiên: USB > 2.4GHz > Bluetooth.
    pub fn detect_and_open(&mut self) -> DeviceStatus {
        let mut usb_cand: Option<(String, String)> = None;
        let mut rf_cand: Option<(String, String)> = None;
        let mut bt_cand: Option<(String, String)> = None;

        if let Ok(entries) = fs::read_dir("/sys/class/hidraw") {
            let mut names: Vec<String> = entries
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();

            for hname in names {
                let sys_dir = format!("/sys/class/hidraw/{}/device", hname);
                let uevent = match fs::read_to_string(format!("{}/uevent", sys_dir)) {
                    Ok(u) => u,
                    Err(_) => continue,
                };
                let (bus, vid, pid) = parse_hid_id(&uevent);
                let hid_name = parse_uevent_field(&uevent, "HID_NAME").unwrap_or_default();
                let hid_phys = parse_uevent_field(&uevent, "HID_PHYS").unwrap_or_default();
                let rd = fs::read(format!("{}/report_descriptor", sys_dir)).unwrap_or_default();
                let dev_path = format!("/dev/{}", hname);

                // 1. USB Có dây (0C45:8006) — ưu tiên node có Feature/Vendor 64B hoặc input0/MI_00
                if vid == USB_VID && pid == USB_PID {
                    let has_64 = has_vendor_report_size(&rd, 64) || hid_phys.ends_with("/input0");
                    if has_64 || usb_cand.is_none() {
                        usb_cand = Some((dev_path, if hid_name.is_empty() { "XINMENG M75 (USB)".into() } else { hid_name }));
                    }
                }
                // 2. 2.4GHz Dongle (05AC:024F) — chính xác MI_03: Usage Page 0xFF60, Report Count 32B (0x20)
                else if vid == DONGLE_VID && pid == DONGLE_PID {
                    if is_m75_24g_vendor_32(&rd) || (rf_cand.is_none() && hid_phys.ends_with("/input3")) {
                        rf_cand = Some((dev_path, if hid_name.is_empty() { "XINMENG M75 (2.4G Dongle)".into() } else { hid_name }));
                    }
                }
                // 3. Bluetooth (Bus 0x0005, tên chứa M75 / XINMENG)
                else if bus == 0x0005 {
                    let up = hid_name.to_uppercase();
                    if up.contains("M75") || up.contains("XINMENG") || up.contains("BT5.0 KB") || up.contains("BT3.0 KB") {
                        bt_cand = Some((dev_path, hid_name));
                    }
                }
            }
        }

        // Nếu đang mở đúng path và mode rồi thì chỉ ping / kiểm tra nhanh
        if let Some((path, name)) = usb_cand {
            return self.open_path(ConnMode::UsbWired, path, name);
        }
        if let Some((path, name)) = rf_cand {
            return self.open_path(ConnMode::Wireless24G, path, name);
        }
        if let Some((path, name)) = bt_cand {
            self.file = None;
            let bat = read_bluetooth_battery();
            self.status = DeviceStatus {
                mode: ConnMode::Bluetooth,
                path,
                name,
                battery: bat,
                permission_denied: false,
                bt_hint: true,
                last_error: String::new(),
            };
            return self.status.clone();
        }

        self.file = None;
        self.status = DeviceStatus::default();
        self.status.clone()
    }

    fn open_path(&mut self, mode: ConnMode, path: String, name: String) -> DeviceStatus {
        if self.file.is_some() && self.status.mode == mode && self.status.path == path {
            if mode == ConnMode::Wireless24G {
                if let Some(b) = self.query_battery_24g() {
                    self.status.battery = Some(b);
                }
            }
            return self.status.clone();
        }

        // Mở với O_NONBLOCK (0x800 trên Linux x86_64/aarch64) để read() không bao giờ treo vĩnh viễn
        match OpenOptions::new().read(true).write(true).custom_flags(0x800).open(&path) {
            Ok(f) => {
                self.file = Some(f);
                self.in_0b_mode = false;
                self.status = DeviceStatus {
                    mode,
                    path,
                    name,
                    battery: None,
                    permission_denied: false,
                    bt_hint: false,
                    last_error: String::new(),
                };
                if mode == ConnMode::Wireless24G {
                    let _ = self.send_24g(&protocol::pkt_24g_ping(), true);
                    self.status.battery = self.query_battery_24g();
                } else if mode == ConnMode::UsbWired {
                    self.status.battery = Some(100);
                }
            }
            Err(e) => {
                self.file = None;
                let denied = e.kind() == std::io::ErrorKind::PermissionDenied;
                self.status = DeviceStatus {
                    mode,
                    path,
                    name,
                    battery: None,
                    permission_denied: denied,
                    bt_hint: false,
                    last_error: if denied {
                        "Thiếu quyền truy cập /dev/hidraw (cần cài udev rule 70-xinmeng-m75.rules)".into()
                    } else {
                        format!("Không mở được thiết bị: {}", e)
                    },
                };
            }
        }
        self.status.clone()
    }

    pub fn query_battery_24g(&mut self) -> Option<u8> {
        if self.status.mode != ConnMode::Wireless24G {
            return self.status.battery;
        }
        let resp = self.send_24g(&protocol::pkt_24g_battery(), true).ok()??;
        if resp[0] == 0x20 && resp[3] > 0 {
            let pct = resp[3].min(100);
            self.status.battery = Some(pct);
            return Some(pct);
        }
        self.status.battery
    }

    pub fn send_24g(&mut self, pkt: &[u8; 33], wait_ack: bool) -> Result<Option<[u8; 32]>, String> {
        self.send_24g_timeout(pkt, wait_ack, 180)
    }

    pub fn send_24g_timeout(&mut self, pkt: &[u8; 33], wait_ack: bool, timeout_ms: u64) -> Result<Option<[u8; 32]>, String> {
        let f = self.file.as_mut().ok_or("Chưa kết nối thiết bị M75")?;
        let fd = f.as_raw_fd();
        drain_input(fd);

        if let Err(e) = f.write_all(pkt) {
            thread::sleep(Duration::from_millis(8));
            f.write_all(pkt).map_err(|e2| format!("HID write lỗi: {} / {}", e, e2))?;
        }

        if !wait_ack {
            return Ok(None);
        }

        // Poll trực tiếp không sleep thừa: trả về ngay trong ~10-18ms khi nhận ACK, timeout đủ dài cho lệnh chuyển mode/commit
        let deadline = std::time::Instant::now() + Duration::from_millis(timeout_ms);
        loop {
            let now = std::time::Instant::now();
            if now >= deadline {
                return Ok(None);
            }
            let rem_ms = (deadline - now).as_millis().min(timeout_ms as u128) as i32;
            if let Some(resp) = read_with_timeout(fd, rem_ms) {
                if resp[0] == pkt[1] && resp[1] == pkt[2] && resp[2] == pkt[3] {
                    return Ok(Some(resp));
                }
            }
        }
    }

    /// Gửi 1 gói 2.4GHz có ACK kèm tự thử lại 1 lần nếu sóng RF rớt gói (chuẩn 0x4501c0 Windows)
    pub fn send_24g_reliable(&mut self, pkt: &[u8; 33]) -> Result<bool, String> {
        let timeout = if pkt[1] == 0x05 || pkt[1] == 0x1F || (pkt[1] == 0x14 && pkt[3] == 20) {
            260
        } else {
            160
        };
        if self.send_24g_timeout(pkt, true, timeout)?.is_some() {
            return Ok(true);
        }
        thread::sleep(Duration::from_millis(6));
        Ok(self.send_24g_timeout(pkt, true, timeout)?.is_some())
    }

    /// Đảm bảo đã thoát khỏi chế độ sóng/nhạc 0x0B trước khi gửi 0x05 hoặc 0x14 (tránh xung đột ACK 0x1F)
    pub fn ensure_exit_0b(&mut self) -> Result<(), String> {
        if self.status.mode == ConnMode::Wireless24G && self.in_0b_mode {
            let _ = self.send_24g_timeout(&protocol::pkt_24g_exit_music(), true, 260)?;
            self.in_0b_mode = false;
            thread::sleep(Duration::from_millis(8));
        }
        Ok(())
    }

    fn send_usb_feature(&mut self, pkt: &[u8; 65], check_ack: bool, delay_ms: u64) -> Result<(), String> {
        let f = self.file.as_mut().ok_or("Chưa kết nối thiết bị M75")?;
        let fd = f.as_raw_fd();
        let mut buf = *pkt;
        thread::sleep(Duration::from_millis(delay_ms));
        let mut ret = unsafe { ioctl(fd, HIDIOCSFEATURE_65, buf.as_mut_ptr()) };
        if ret < 0 {
            for _ in 0..5 {
                thread::sleep(Duration::from_millis(delay_ms));
                ret = unsafe { ioctl(fd, HIDIOCSFEATURE_65, buf.as_mut_ptr()) };
                if ret >= 0 { break; }
            }
        }
        if ret < 0 {
            return Err("USB HIDIOCSFEATURE thất bại".into());
        }
        if check_ack {
            thread::sleep(Duration::from_millis(delay_ms));
            let mut gbuf = *pkt;
            let _ = unsafe { ioctl(fd, HIDIOCGFEATURE_65, gbuf.as_mut_ptr()) };
        }
        Ok(())
    }

    pub fn apply_light(&mut self, cfg: LightConfig) -> Result<(), String> {
        match self.status.mode {
            ConnMode::Wireless24G => {
                self.ensure_exit_0b()?;
                let p = protocol::pkt_24g_light(cfg);
                if !self.send_24g_reliable(&p)? {
                    return Err("Bàn phím M75 (2.4GHz) không phản hồi — nhấn 1 phím bất kỳ để đánh thức rồi thử lại".into());
                }
                Ok(())
            }
            ConnMode::UsbWired => {
                for (pkt, ack) in protocol::usb_light_sequence(cfg) {
                    self.send_usb_feature(&pkt, ack, 35)?;
                }
                Ok(())
            }
            ConnMode::Bluetooth => Err("Chế độ Bluetooth của M75 không mở kênh ghi cấu hình HID (giống app Windows). Hãy dùng USB/2.4GHz hoặc kết nối qua PC Bridge.".into()),
            ConnMode::Disconnected => Err("Chưa phát hiện bàn phím XINMENG M75".into()),
        }
    }

    /// Gửi 1 gói sóng real-time 2.4GHz (0x0B — ~12ms, 0 ghi Flash, 25-30 FPS siêu mượt không lag!)
    pub fn send_24g_wave_frame(&mut self, foremode: u8, backmode: u8, back_brightness: u8, cols: &[u8; 21]) -> Result<bool, String> {
        if self.status.mode == ConnMode::Wireless24G {
            let p = protocol::pkt_24g_music(foremode, backmode, back_brightness, cols);
            let ok = self.send_24g_timeout(&p, true, 120)?.is_some();
            if ok {
                self.in_0b_mode = true;
            }
            return Ok(ok);
        }
        Ok(false)
    }

    /// Gửi 1 khung Per-Key thời gian thực trên USB Wired (lệnh 04 20, RAM thuần không ghi Flash)
    pub fn send_fx_usb_frame(&mut self, colors: &[(u8, u8, u8, u8)]) -> Result<(), String> {
        if self.status.mode == ConnMode::UsbWired {
            for pkt in protocol::usb_realtime_rgb_sequence(colors) {
                self.send_usb_feature(&pkt, false, 2)?;
            }
        }
        Ok(())
    }

    pub fn apply_user_light(&mut self, brightness: u8, colors: &[(u8, u8, u8, u8)]) -> Result<(), String> {
        match self.status.mode {
            ConnMode::Wireless24G => {
                self.ensure_exit_0b()?;
                let pkts = protocol::pkts_24g_user_light(brightness, colors);
                // Bắt buộc chờ ACK đủ 22 gói (1 gói 0x05 mode=0x80 + 21 gói 0x14 đúng chuẩn Windows 0x44ca60)
                let mut misses = 0u8;
                for (i, p) in pkts.iter().enumerate() {
                    if self.send_24g_reliable(p)? {
                        misses = 0;
                    } else {
                        misses += 1;
                        if i == 0 || misses >= 3 {
                            return Err("Bàn phím M75 (2.4GHz) đang ngủ tiết kiệm pin — nhấn 1 phím bất kỳ để đánh thức rồi bấm lại".into());
                        }
                    }
                    thread::sleep(Duration::from_millis(if i == 0 { 4 } else { 2 }));
                }
                Ok(())
            }
            ConnMode::UsbWired => {
                for (pkt, ack) in protocol::usb_user_light_sequence(brightness, colors) {
                    self.send_usb_feature(&pkt, ack, 20)?;
                }
                Ok(())
            }
            ConnMode::Bluetooth => Err("Cần kết nối USB hoặc 2.4GHz để nạp Per-Key RGB".into()),
            ConnMode::Disconnected => Err("Chưa phát hiện bàn phím XINMENG M75".into()),
        }
    }

    /// Gửi frame nhạc real-time (2.4GHz gửi 0x0B có ACK chuẩn Windows; USB gửi Per-Key 512B không ghi flash)
    pub fn send_music_frame(
        &mut self,
        foremode: u8,
        backmode: u8,
        back_brightness: u8,
        cols: &[u8; 21],
        usb_colors: &[(u8, u8, u8, u8)],
    ) -> Result<(), String> {
        match self.status.mode {
            ConnMode::Wireless24G => {
                let p = protocol::pkt_24g_music(foremode, backmode, back_brightness, cols);
                if self.send_24g_timeout(&p, true, 100)?.is_some() {
                    self.in_0b_mode = true;
                }
                Ok(())
            }
            ConnMode::UsbWired => {
                for pkt in protocol::usb_realtime_rgb_sequence(usb_colors) {
                    self.send_usb_feature(&pkt, false, 2)?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    pub fn exit_music(&mut self) -> Result<(), String> {
        self.ensure_exit_0b()
    }

    pub fn send_realtime_rgb(&mut self, colors: &[(u8, u8, u8, u8)], fallback_avg: (u8, u8, u8), brightness: u8) -> Result<(), String> {
        match self.status.mode {
            ConnMode::UsbWired => {
                for pkt in protocol::usb_realtime_rgb_sequence(colors) {
                    self.send_usb_feature(&pkt, false, 2)?;
                }
                Ok(())
            }
            ConnMode::Wireless24G => {
                // shortcut: 2.4GHz không có RAM realtime 512B riêng nên đồng bộ màu chủ đạo không ghi đè flash liên tục
                let p = protocol::pkt_24g_light(LightConfig {
                    mode: 1,
                    r: fallback_avg.0,
                    g: fallback_avg.1,
                    b: fallback_avg.2,
                    colorful: false,
                    brightness,
                    speed: 3,
                    direction: 0,
                });
                self.send_24g(&p, false)?;
                Ok(())
            }
            _ => Ok(()),
        }
    }

    pub fn apply_system(&mut self, cfg: SystemConfig) -> Result<(), String> {
        match self.status.mode {
            ConnMode::Wireless24G => {
                self.send_24g(&protocol::pkt_24g_system(cfg), true)?;
                Ok(())
            }
            ConnMode::UsbWired => {
                for (pkt, ack) in protocol::usb_system_sequence(cfg) {
                    self.send_usb_feature(&pkt, ack, 35)?;
                }
                Ok(())
            }
            ConnMode::Bluetooth => Err("Cần kết nối USB hoặc 2.4GHz để đổi cài đặt hệ thống".into()),
            ConnMode::Disconnected => Err("Chưa phát hiện bàn phím XINMENG M75".into()),
        }
    }

    pub fn apply_single_key(&mut self, fn_layer: bool, key_index: u8, action: &KeyAction, all_overrides: &[(u8, KeyAction)]) -> Result<(), String> {
        match self.status.mode {
            ConnMode::Wireless24G => {
                let p = protocol::pkt_24g_single_key(fn_layer, key_index, action);
                self.send_24g(&p, true)?;
                Ok(())
            }
            ConnMode::UsbWired => {
                for (pkt, ack) in protocol::usb_keymap_sequence(fn_layer, all_overrides) {
                    self.send_usb_feature(&pkt, ack, 25)?;
                }
                Ok(())
            }
            ConnMode::Bluetooth => Err("Cần kết nối USB hoặc 2.4GHz để đổi phím".into()),
            ConnMode::Disconnected => Err("Chưa phát hiện bàn phím XINMENG M75".into()),
        }
    }

    pub fn apply_full_keymap(&mut self, fn_layer: bool, overrides: &[(u8, KeyAction)]) -> Result<(), String> {
        match self.status.mode {
            ConnMode::Wireless24G => {
                for p in protocol::pkts_24g_full_keymap(fn_layer, overrides) {
                    self.send_24g_reliable(&p)?;
                    thread::sleep(Duration::from_millis(2));
                }
                Ok(())
            }
            ConnMode::UsbWired => {
                for (pkt, ack) in protocol::usb_keymap_sequence(fn_layer, overrides) {
                    self.send_usb_feature(&pkt, ack, 25)?;
                }
                Ok(())
            }
            ConnMode::Bluetooth => Err("Cần kết nối USB hoặc 2.4GHz để nạp keymap".into()),
            ConnMode::Disconnected => Err("Chưa phát hiện bàn phím XINMENG M75".into()),
        }
    }

    pub fn apply_macros(&mut self, macros: &[Vec<MacroStep>]) -> Result<(), String> {
        match self.status.mode {
            ConnMode::Wireless24G => {
                for p in protocol::pkts_24g_macros(macros) {
                    self.send_24g_reliable(&p)?;
                    thread::sleep(Duration::from_millis(2));
                }
                Ok(())
            }
            ConnMode::UsbWired => {
                for (pkt, ack) in protocol::usb_macros_sequence(macros) {
                    self.send_usb_feature(&pkt, ack, 25)?;
                }
                Ok(())
            }
            ConnMode::Bluetooth => Err("Cần kết nối USB hoặc 2.4GHz để nạp macro".into()),
            ConnMode::Disconnected => Err("Chưa phát hiện bàn phím XINMENG M75".into()),
        }
    }

    pub fn factory_reset(&mut self) -> Result<(), String> {
        match self.status.mode {
            ConnMode::Wireless24G => {
                self.send_24g(&protocol::pkt_24g_reset(), true)?;
                Ok(())
            }
            ConnMode::UsbWired => {
                // Khôi phục keymap + light mặc định
                self.apply_light(LightConfig {
                    mode: 11, r: 255, g: 0, b: 128, colorful: true, brightness: 5, speed: 3, direction: 0,
                })?;
                self.apply_full_keymap(false, &[])?;
                self.apply_full_keymap(true, &[])
            }
            ConnMode::Bluetooth => Err("Cần kết nối USB hoặc 2.4GHz để khôi phục cài đặt gốc".into()),
            ConnMode::Disconnected => Err("Chưa phát hiện bàn phím XINMENG M75".into()),
        }
    }
}

fn drain_input(fd: i32) {
    let mut tmp = [0u8; 64];
    for _ in 0..8 {
        let mut pfd = PollFd { fd, events: POLLIN, revents: 0 };
        let ready = unsafe { poll(&mut pfd, 1, 0) };
        if ready <= 0 { break; }
        let mut f: std::mem::ManuallyDrop<File> =
            unsafe { std::mem::ManuallyDrop::new(std::os::unix::io::FromRawFd::from_raw_fd(fd)) };
        if f.read(&mut tmp).unwrap_or(0) == 0 { break; }
    }
}

fn read_with_timeout(fd: i32, timeout_ms: i32) -> Option<[u8; 32]> {
    let mut pfd = PollFd { fd, events: POLLIN, revents: 0 };
    let ready = unsafe { poll(&mut pfd, 1, timeout_ms) };
    if ready > 0 && (pfd.revents & POLLIN) != 0 {
        let mut buf = [0u8; 32];
        let mut f: std::mem::ManuallyDrop<File> =
            unsafe { std::mem::ManuallyDrop::new(std::os::unix::io::FromRawFd::from_raw_fd(fd)) };
        if let Ok(n) = f.read(&mut buf) {
            if n > 0 { return Some(buf); }
        }
    }
    None
}

fn parse_uevent_field(uevent: &str, key: &str) -> Option<String> {
    let prefix = format!("{}=", key);
    uevent.lines().find_map(|l| l.strip_prefix(&prefix).map(|v| v.trim().to_string()))
}

fn parse_hid_id(uevent: &str) -> (u16, u16, u16) {
    if let Some(id) = parse_uevent_field(uevent, "HID_ID") {
        let parts: Vec<&str> = id.split(':').collect();
        if parts.len() == 3 {
            let bus = u16::from_str_radix(parts[0], 16).unwrap_or(0);
            let vid = u16::from_str_radix(parts[1], 16).unwrap_or(0);
            let pid = u16::from_str_radix(parts[2], 16).unwrap_or(0);
            return (bus, vid, pid);
        }
    }
    (0, 0, 0)
}

/// Kiểm tra descriptor 2.4G MI_03: Usage Page 0xFF60 (06 60 ff), Usage 0x61 (09 61), Report Count 32 (95 20)
fn is_m75_24g_vendor_32(rd: &[u8]) -> bool {
    rd.windows(3).any(|w| w == [0x06, 0x60, 0xFF])
        && rd.windows(2).any(|w| w == [0x95, 0x20])
}

fn has_vendor_report_size(rd: &[u8], sz: u8) -> bool {
    rd.windows(2).any(|w| w == [0x95, sz])
}

fn read_bluetooth_battery() -> Option<u8> {
    let ps = Path::new("/sys/class/power_supply");
    if let Ok(entries) = fs::read_dir(ps) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_lowercase();
            if name.starts_with("hid-") || name.contains("m75") || name.contains("xinmeng") {
                if let Ok(cap) = fs::read_to_string(e.path().join("capacity")) {
                    if let Ok(v) = cap.trim().parse::<u8>() {
                        return Some(v.min(100));
                    }
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptor_detection_matches_real_m75_dump() {
        // Descriptor thật từ /sys/class/hidraw/hidraw6 (MI_03) và hidraw7 (MI_04) của M75
        let mi03 = hex_to_bytes("0660ff0961a1010962150026ff009520750881020963150026ff00952075089102c0");
        let mi04 = hex_to_bytes("0660ff0961a1010962150026ff009540750881020963150026ff00954075089102c0");
        assert!(is_m75_24g_vendor_32(&mi03));
        assert!(!is_m75_24g_vendor_32(&mi04));
    }

    fn hex_to_bytes(s: &str) -> Vec<u8> {
        (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i+2], 16).unwrap()).collect()
    }
}
