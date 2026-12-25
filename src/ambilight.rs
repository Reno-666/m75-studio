// Tính năng cao cấp:
// 1. Ambilight (Đồng bộ đèn bàn phím theo màu màn hình thời gian thực trên X11/Wayland)
// 2. WPM Reactive Glow (Đổi màu theo tốc độ gõ)
// 3. Smart App Auto-Profile (Tự đổi profile LED theo cửa sổ ứng dụng đang mở trên Linux)
// 4. Smart Battery Guardian (Tự hạ độ sáng khi pin yếu)

use std::ffi::{c_char, c_int, c_uint, c_ulong, c_void};
use std::process::Command;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::thread;
use std::time::{Duration, Instant};

use crate::hid::M75Device;
use crate::keymap_data::M75_KEYS;
use crate::protocol::{ConnMode, LightConfig};

#[derive(Clone, Debug)]
pub struct ProFeaturesConfig {
    pub ambilight_enabled: bool,
    pub ambilight_saturation: f32,
    pub ambilight_brightness: u8,
    pub wpm_glow_enabled: bool,
    pub current_wpm: u16,
    pub battery_guard_enabled: bool,
    pub battery_guard_threshold: u8,
    pub auto_profile_enabled: bool,
    pub app_rules: Vec<(String, String)>, // (pattern in window title, preset id)
}

impl Default for ProFeaturesConfig {
    fn default() -> Self {
        Self {
            ambilight_enabled: false,
            ambilight_saturation: 1.4,
            ambilight_brightness: 4,
            wpm_glow_enabled: false,
            current_wpm: 0,
            battery_guard_enabled: true,
            battery_guard_threshold: 20,
            auto_profile_enabled: false,
            app_rules: vec![
                ("code".into(), "dev_ide".into()),
                ("steam".into(), "fps_pro".into()),
                ("spotify".into(), "cyberpunk".into()),
            ],
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ProTelemetry {
    pub active_window: String,
    pub matched_rule: String,
    pub ambilight_avg: [u8; 3],
    pub battery_guard_triggered: bool,
}

pub struct ProEngine {
    pub config: Arc<Mutex<ProFeaturesConfig>>,
    pub telemetry: Arc<Mutex<ProTelemetry>>,
    running: Arc<AtomicBool>,
}

impl ProEngine {
    pub fn new() -> Self {
        Self {
            config: Arc::new(Mutex::new(ProFeaturesConfig::default())),
            telemetry: Arc::new(Mutex::new(ProTelemetry::default())),
            running: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn start(&self, device: Arc<Mutex<M75Device>>) {
        if self.running.swap(true, Ordering::SeqCst) {
            return;
        }
        let cfg = self.config.clone();
        let tele = self.telemetry.clone();
        let run = self.running.clone();

        thread::spawn(move || {
            let mut x11 = X11Sampler::try_open();
            let mut last_24g_send = Instant::now() - Duration::from_secs(10);
            let mut last_win_check = Instant::now() - Duration::from_secs(10);
            let mut last_bat_check = Instant::now() - Duration::from_secs(30);
            let mut last_rule = String::new();
            let mut guard_applied = false;
            let mut last_avg = (0u8, 0u8, 0u8);

            while run.load(Ordering::Relaxed) {
                let c = cfg.lock().unwrap().clone();

                // 1. Ambilight Screen Sync
                if c.ambilight_enabled {
                    let grid = x11.as_mut().and_then(|s| s.sample_15x6(c.ambilight_saturation));
                    if let Some((colors, avg)) = grid {
                        if let Ok(mut t) = tele.lock() {
                            t.ambilight_avg = [avg.0, avg.1, avg.2];
                        }
                        if let Ok(mut d) = device.lock() {
                            match d.status.mode {
                                ConnMode::UsbWired => {
                                    let _ = d.send_realtime_rgb(&colors, avg, c.ambilight_brightness);
                                }
                                ConnMode::Wireless24G => {
                                    // Trên 2.4GHz chỉ cập nhật khi màu đổi đáng kể & cách nhau >= 220ms để tiết kiệm pin/flash
                                    let diff = (avg.0 as i32 - last_avg.0 as i32).abs()
                                        + (avg.1 as i32 - last_avg.1 as i32).abs()
                                        + (avg.2 as i32 - last_avg.2 as i32).abs();
                                    if diff > 24 && last_24g_send.elapsed() >= Duration::from_millis(220) {
                                        last_avg = avg;
                                        last_24g_send = Instant::now();
                                        let _ = d.send_realtime_rgb(&colors, avg, c.ambilight_brightness);
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    thread::sleep(Duration::from_millis(65));
                    continue;
                }

                // 2. WPM Reactive Glow
                if c.wpm_glow_enabled && last_24g_send.elapsed() >= Duration::from_millis(350) {
                    last_24g_send = Instant::now();
                    let (r, g, b) = wpm_to_color(c.current_wpm);
                    if (r, g, b) != last_avg {
                        last_avg = (r, g, b);
                        if let Ok(mut d) = device.lock() {
                            let _ = d.apply_light(LightConfig {
                                mode: 1, r, g, b, colorful: false, brightness: 4, speed: 3, direction: 0,
                            });
                        }
                    }
                }

                // 3. Smart App Auto-Profile (mỗi 1.5s)
                if c.auto_profile_enabled && last_win_check.elapsed() >= Duration::from_millis(1500) {
                    last_win_check = Instant::now();
                    let title = query_active_window();
                    let low = title.to_lowercase();
                    let matched = c.app_rules.iter()
                        .find(|(pat, _)| !pat.is_empty() && low.contains(&pat.to_lowercase()))
                        .map(|(_, preset)| preset.clone())
                        .unwrap_or_default();

                    if let Ok(mut t) = tele.lock() {
                        t.active_window = title;
                        t.matched_rule = matched.clone();
                    }
                    if !matched.is_empty() && matched != last_rule {
                        last_rule = matched.clone();
                        let preset_cfg = preset_light_config(&matched);
                        if let Ok(mut d) = device.lock() {
                            let _ = d.apply_light(preset_cfg);
                        }
                    }
                }

                // 4. Smart Battery Guardian (mỗi 20s)
                if c.battery_guard_enabled && last_bat_check.elapsed() >= Duration::from_secs(20) {
                    last_bat_check = Instant::now();
                    if let Ok(mut d) = device.lock() {
                        if d.status.mode == ConnMode::Wireless24G {
                            if let Some(pct) = d.query_battery_24g() {
                                if pct <= c.battery_guard_threshold && !guard_applied {
                                    guard_applied = true;
                                    let _ = d.apply_light(LightConfig {
                                        mode: 1, r: 245, g: 158, b: 11, colorful: false, brightness: 1, speed: 2, direction: 0,
                                    });
                                    if let Ok(mut t) = tele.lock() {
                                        t.battery_guard_triggered = true;
                                    }
                                } else if pct > c.battery_guard_threshold + 5 {
                                    guard_applied = false;
                                    if let Ok(mut t) = tele.lock() {
                                        t.battery_guard_triggered = false;
                                    }
                                }
                            }
                        }
                    }
                }

                thread::sleep(Duration::from_millis(120));
            }
        });
    }
}

pub fn wpm_to_color(wpm: u16) -> (u8, u8, u8) {
    match wpm {
        0..=25 => (6, 182, 212),    // Cool Cyan (nhàn nhã)
        26..=55 => (124, 58, 237),  // Neon Violet (tập trung)
        56..=85 => (249, 115, 22),  // Solar Orange (tốc độ cao)
        _ => (244, 63, 94),         // Laser Crimson (overdrive!)
    }
}

pub fn preset_light_config(preset: &str) -> LightConfig {
    match preset {
        "fps_pro" => LightConfig { mode: 1, r: 244, g: 63, b: 94, colorful: false, brightness: 5, speed: 3, direction: 0 },
        "dev_ide" => LightConfig { mode: 1, r: 6, g: 182, b: 212, colorful: false, brightness: 4, speed: 2, direction: 0 },
        "cyberpunk" => LightConfig { mode: 11, r: 168, g: 85, b: 247, colorful: true, brightness: 5, speed: 4, direction: 0 },
        "stealth" => LightConfig { mode: 7, r: 148, g: 163, b: 184, colorful: false, brightness: 2, speed: 2, direction: 0 },
        _ => LightConfig { mode: 11, r: 124, g: 58, b: 237, colorful: true, brightness: 5, speed: 3, direction: 0 },
    }
}

fn query_active_window() -> String {
    if let Ok(out) = Command::new("xdotool").args(["getactivewindow", "getwindowname"]).output() {
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !s.is_empty() { return s; }
        }
    }
    if let Ok(out) = Command::new("hyprctl").args(["activewindow"]).output() {
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout);
            for ln in s.lines() {
                if let Some(v) = ln.trim().strip_prefix("class:") {
                    return v.trim().to_string();
                }
            }
        }
    }
    String::new()
}

// ==================== X11 Fast Screen Sampler via dlopen ====================

const RTLD_LAZY: c_int = 1;
extern "C" {
    fn dlopen(filename: *const c_char, flag: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

#[repr(C)]
struct XImage {
    width: c_int,
    height: c_int,
    xoffset: c_int,
    format: c_int,
    data: *mut c_char,
    byte_order: c_int,
    bitmap_unit: c_int,
    bitmap_bit_order: c_int,
    bitmap_pad: c_int,
    depth: c_int,
    bytes_per_line: c_int,
    bits_per_pixel: c_int,
    red_mask: c_ulong,
    green_mask: c_ulong,
    blue_mask: c_ulong,
    obdata: *mut c_void,
    f_create: *mut c_void,
    f_destroy: Option<unsafe extern "C" fn(*mut XImage) -> c_int>,
    f_get_pixel: Option<unsafe extern "C" fn(*mut XImage, c_int, c_int) -> c_ulong>,
}

#[repr(C)]
struct XWindowAttributes {
    x: c_int,
    y: c_int,
    width: c_int,
    height: c_int,
    _pad: [u8; 160],
}

type FnXOpenDisplay = unsafe extern "C" fn(*const c_char) -> *mut c_void;
type FnXDefaultRootWindow = unsafe extern "C" fn(*mut c_void) -> c_ulong;
type FnXGetWindowAttributes = unsafe extern "C" fn(*mut c_void, c_ulong, *mut XWindowAttributes) -> c_int;
type FnXGetImage = unsafe extern "C" fn(*mut c_void, c_ulong, c_int, c_int, c_uint, c_uint, c_ulong, c_int) -> *mut XImage;

struct X11Sampler {
    dpy: *mut c_void,
    root: c_ulong,
    w: c_int,
    h: c_int,
    get_image: FnXGetImage,
}

impl X11Sampler {
    fn try_open() -> Option<Self> {
        unsafe {
            let lib = dlopen(b"libX11.so.6\0".as_ptr() as *const c_char, RTLD_LAZY);
            if lib.is_null() { return None; }
            let open_dpy: FnXOpenDisplay = std::mem::transmute(dlsym(lib, b"XOpenDisplay\0".as_ptr() as *const c_char));
            let def_root: FnXDefaultRootWindow = std::mem::transmute(dlsym(lib, b"XDefaultRootWindow\0".as_ptr() as *const c_char));
            let get_attr: FnXGetWindowAttributes = std::mem::transmute(dlsym(lib, b"XGetWindowAttributes\0".as_ptr() as *const c_char));
            let get_img_ptr = dlsym(lib, b"XGetImage\0".as_ptr() as *const c_char);
            if get_img_ptr.is_null() { return None; }
            let get_image: FnXGetImage = std::mem::transmute(get_img_ptr);

            let dpy = open_dpy(std::ptr::null());
            if dpy.is_null() { return None; }
            let root = def_root(dpy);
            let mut attr: XWindowAttributes = std::mem::zeroed();
            if get_attr(dpy, root, &mut attr) == 0 || attr.width <= 0 || attr.height <= 0 {
                return None;
            }
            Some(Self { dpy, root, w: attr.width, h: attr.height, get_image })
        }
    }

    fn sample_15x6(&mut self, sat: f32) -> Option<(Vec<(u8, u8, u8, u8)>, (u8, u8, u8))> {
        // Lấy mẫu lưới 15x6 điểm trực tiếp từ root window (chỉ đọc 1x1 pixel mỗi vùng => cực nhẹ!)
        let mut grid = [[(0u8, 0u8, 0u8); 15]; 6];
        let (mut sr, mut sg, mut sb) = (0u32, 0u32, 0u32);
        let mut count = 0u32;

        for row in 0..6 {
            let py = ((row as i32 * 2 + 1) * self.h / 12).clamp(0, self.h - 1);
            for col in 0..15 {
                let px = ((col as i32 * 2 + 1) * self.w / 30).clamp(0, self.w - 1);
                let img = unsafe { (self.get_image)(self.dpy, self.root, px, py, 1, 1, !0u64, 2) };
                if img.is_null() { continue; }
                let (r, g, b) = unsafe {
                    let px_val = if let Some(gp) = (*img).f_get_pixel { gp(img, 0, 0) } else { 0 };
                    if let Some(dest) = (*img).f_destroy { dest(img); }
                    let r = ((px_val >> 16) & 0xFF) as u8;
                    let g = ((px_val >> 8) & 0xFF) as u8;
                    let b = (px_val & 0xFF) as u8;
                    boost_sat(r, g, b, sat)
                };
                grid[row][col] = (r, g, b);
                sr += r as u32;
                sg += g as u32;
                sb += b as u32;
                count += 1;
            }
        }
        if count == 0 { return None; }
        let avg = ((sr / count) as u8, (sg / count) as u8, (sb / count) as u8);
        let colors = M75_KEYS
            .iter()
            .map(|k| {
                let (r, g, b) = grid[(k.row as usize).min(5)][(k.col as usize).min(14)];
                (k.light_index, r, g, b)
            })
            .collect();
        Some((colors, avg))
    }
}

fn boost_sat(r: u8, g: u8, b: u8, sat: f32) -> (u8, u8, u8) {
    let avg = (r as f32 + g as f32 + b as f32) / 3.0;
    let nr = (avg + (r as f32 - avg) * sat).clamp(0.0, 255.0) as u8;
    let ng = (avg + (g as f32 - avg) * sat).clamp(0.0, 255.0) as u8;
    let nb = (avg + (b as f32 - avg) * sat).clamp(0.0, 255.0) as u8;
    (nr, ng, nb)
}
