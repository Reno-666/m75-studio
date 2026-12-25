// Live Studio FX Engine — Bộ hiệu ứng hoạt ảnh mượt mà, không lag cho XINMENG M75 (USB & 2.4GHz)
// 1. Nhóm Wave 30 FPS (2.4GHz dùng gói 0x0B chỉ 12ms — siêu mượt 25-30 FPS, 0 ghi Flash, 0 lag gõ phím!)
// 2. Nhóm Per-Key Art (gồm "Nhịp tim Tím ECG → Trái Tim Đỏ", Bắc Cực Quang, Ma Trận, Lửa, Pháo Hoa, Sao Băng,
//    Cyber Scanner, Thiên Hà, Đại Dương, Hoa Anh Đào, Siêu Xe, Cầu Vồng 3D):
//    - USB Wired: 16 FPS trên RAM thuần (04 20)
//    - 2.4GHz Wireless: Gửi đủ 21 chunk 0x14 có ACK từng gói (đúng chuẩn Windows 0x4501c0) và NHẢ LOCK sau mỗi gói
//      + kiểm tra generation counter để người dùng bấm nút là dừng/chuyển ngay trong < 20ms!

use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Arc, Mutex,
};
use std::thread;
use std::time::{Duration, Instant};

use crate::hid::M75Device;
use crate::keymap_data::M75_KEYS;
use crate::protocol::{boost_rgb, pkts_24g_user_light_chunks, ConnMode};

// Đường chạy sóng điện tâm đồ ECG màu tím (10 bước từ trái sang phải đúng bản đồ phím M75)
const ECG_STEPS: &[&[u8]] = &[
    &[55],       // Caps
    &[56],       // A
    &[74, 92],   // Z + Win_L (đáy Q)
    &[75],       // X
    &[57],       // S
    &[41],       // R
    &[24],       // 5 (đỉnh R)
    &[42],       // T
    &[59],       // F
    &[60],       // G (chạm cửa trái tim)
];

// Hình Trái Tim Đỏ 21 phím nửa phải bàn phím M75 (khớp 100% ảnh mẫu)
const HEART_KEYS: &[u8] = &[
    26, 27, 29, 30,                     // Hàng 1: 7, 8, 0, -
    43, 44, 45, 46, 47, 48,             // Hàng 2: Y, U, I, O, P, [
    61, 62, 63, 64, 65, 66,             // Hàng 3: H, J, K, L, ;, '
    79, 80, 81, 82,                     // Hàng 4: N, M, ,, .
    96,                                 // Hàng 5: Fn
];

#[derive(Clone, Debug)]
pub struct FxConfig {
    pub enabled: bool,
    pub effect: String,
    pub speed: u8,          // 1..5
    pub brightness: u8,     // 1..5
    pub primary: [u8; 3],   // Màu chính (mặc định tím hồng 230,0,255)
    pub secondary: [u8; 3], // Màu phụ (mặc định đỏ tim 255,0,20)
    pub boost: bool,        // Luminance Boost
}

impl Default for FxConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            effect: "heartbeat".into(),
            speed: 3,
            brightness: 5,
            primary: [230, 0, 255],
            secondary: [255, 0, 20],
            boost: true,
        }
    }
}

pub struct FxEngine {
    pub config: Arc<Mutex<FxConfig>>,
    pub generation: Arc<AtomicU64>,
    running: Arc<AtomicBool>,
}

impl FxEngine {
    pub fn new() -> Self {
        Self {
            config: Arc::new(Mutex::new(FxConfig::default())),
            generation: Arc::new(AtomicU64::new(0)),
            running: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Tăng generation để ngắt ngay giữa chừng vòng gửi 21 chunk nếu người dùng vừa đổi/tắt hiệu ứng (< 20ms!)
    pub fn cancel_current(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
    }

    pub fn is_enabled(&self) -> bool {
        self.config.lock().map(|c| c.enabled).unwrap_or(false)
    }

    pub fn start(&self, device: Arc<Mutex<M75Device>>) {
        if self.running.swap(true, Ordering::SeqCst) {
            return;
        }
        let cfg = self.config.clone();
        let gen = self.generation.clone();
        let run = self.running.clone();

        thread::spawn(move || {
            let mut mode_24g_inited = false;
            let mut was_wave_24g = false;
            let mut last_brightness = 5u8;
            let mut step_24g: u32 = 0;
            let start_time = Instant::now();

            while run.load(Ordering::Relaxed) {
                let c = cfg.lock().unwrap().clone();
                if !c.enabled {
                    if was_wave_24g {
                        if let Ok(mut d) = device.lock() {
                            let _ = d.exit_music();
                        }
                        was_wave_24g = false;
                    }
                    mode_24g_inited = false;
                    step_24g = 0;
                    thread::sleep(Duration::from_millis(80));
                    continue;
                }

                let my_gen = gen.load(Ordering::SeqCst);
                let mode = device.lock().map(|d| d.status.mode).unwrap_or(ConnMode::Disconnected);
                let speed_mul = 0.45 + (c.speed.clamp(1, 5) as f32) * 0.28;
                let t = start_time.elapsed().as_secs_f32() * speed_mul;

                // 1. Nhóm Wave 30 FPS siêu mượt qua gói real-time 0x0B (12ms trên 2.4GHz, 0 ghi Flash, 0 lag!)
                if is_wave_30fps_effect(&c.effect) && mode == ConnMode::Wireless24G {
                    mode_24g_inited = false;
                    let (fore, back, bg_b, cols) = render_24g_wave(&c.effect, t);
                    if let Ok(mut d) = device.lock() {
                        let _ = d.send_24g_wave_frame(fore, back, bg_b, &cols);
                    }
                    was_wave_24g = true;
                    thread::sleep(Duration::from_millis(36)); // ~25-28 FPS cực mượt!
                    continue;
                }

                if was_wave_24g {
                    if let Ok(mut d) = device.lock() {
                        let _ = d.exit_music();
                    }
                    was_wave_24g = false;
                }

                // 2. USB Wired: 16 FPS thực trên RAM (lệnh 04 20, không ghi Flash)
                if mode == ConnMode::UsbWired {
                    let frame = render_fx_frame(&c, t);
                    if let Ok(mut d) = device.lock() {
                        let _ = d.send_fx_usb_frame(&frame);
                    }
                    thread::sleep(Duration::from_millis(60));
                    continue;
                }

                // 3. 2.4GHz Wireless Per-Key Art (như Nhịp tim Tím → Trái Tim Đỏ):
                // Gửi đủ 21/21 chunk 0x14 CÓ ACK (đúng chuẩn firmware) + NHẢ LOCK sau mỗi chunk để UI phản hồi < 20ms!
                if mode == ConnMode::Wireless24G {
                    if !mode_24g_inited || last_brightness != c.brightness {
                        if let Ok(mut d) = device.lock() {
                            let _ = d.begin_fx_24g(c.brightness);
                        }
                        mode_24g_inited = true;
                        last_brightness = c.brightness;
                    }

                    // Với heartbeat trên 2.4GHz, dùng kịch bản 6 pha sắc nét để nhìn thấy rõ dòng tím chạy -> tim đỏ bừng sáng!
                    let frame = if c.effect == "heartbeat" {
                        render_heartbeat_24g_step(step_24g, &c)
                    } else {
                        render_fx_frame(&c, (step_24g as f32) * (0.42 + (c.speed as f32) * 0.14))
                    };
                    step_24g = step_24g.wrapping_add(1);

                    let pkts = pkts_24g_user_light_chunks(&frame);
                    let mut aborted = false;
                    let mut sleeping = false;
                    let mut misses = 0u8;
                    for p in &pkts {
                        // Kiểm tra hủy tức thì trước mỗi gói (~18ms) -> bấm nút tắt/đổi là dừng ngay!
                        if gen.load(Ordering::SeqCst) != my_gen || !cfg.lock().unwrap().enabled {
                            aborted = true;
                            break;
                        }
                        let ack_ok = device.lock().ok().and_then(|mut d| d.send_24g_reliable(p).ok()).unwrap_or(false);
                        if ack_ok {
                            misses = 0;
                        } else {
                            misses += 1;
                            if misses >= 2 {
                                // Bàn phím đang ngủ 2.4G -> dừng khung sớm, đợi 800ms rồi thử lại không làm lag!
                                sleeping = true;
                                mode_24g_inited = false;
                                break;
                            }
                        }
                        // Nhả lock + nghỉ 2ms để luồng HTTP API xen vào tức thì và không nghẽn gõ phím
                        thread::sleep(Duration::from_millis(2));
                    }

                    if sleeping {
                        for _ in 0..16 {
                            if gen.load(Ordering::SeqCst) != my_gen || !cfg.lock().unwrap().enabled { break; }
                            thread::sleep(Duration::from_millis(50));
                        }
                    } else if !aborted {
                        // Nhịp nghỉ giữa các khung hình trên 2.4GHz theo tốc độ (1..5), giúp sóng RF thoáng 100%
                        let rest_ms = match c.speed.clamp(1, 5) {
                            5 => 120,
                            4 => 220,
                            3 => 340,
                            2 => 520,
                            _ => 750,
                        };
                        let chunks = rest_ms / 40;
                        for _ in 0..chunks {
                            if gen.load(Ordering::SeqCst) != my_gen || !cfg.lock().unwrap().enabled {
                                break;
                            }
                            thread::sleep(Duration::from_millis(40));
                        }
                    }
                } else {
                    thread::sleep(Duration::from_millis(200));
                }
            }
        });
    }
}

pub fn is_wave_30fps_effect(effect: &str) -> bool {
    matches!(
        effect,
        "wave_rainbow" | "wave_cyber" | "wave_laser" | "wave_ocean" | "wave_heartbeat_fast"
    )
}

/// Tạo 21 cột (chiều cao 0..6) cho nhóm hiệu ứng Real-time 30 FPS qua gói 0x0B trên 2.4GHz!
pub fn render_24g_wave(effect: &str, t: f32) -> (u8, u8, u8, [u8; 21]) {
    let mut cols = [0u8; 21];
    match effect {
        // Sóng Cầu Vồng 30 FPS (foremode=1 Rainbow, nền tắt)
        "wave_rainbow" => {
            for i in 0..21 {
                let v = ((i as f32 * 0.48 - t * 4.5).sin() * 0.5 + 0.5) * 6.0;
                cols[i] = v.round().clamp(1.0, 6.0) as u8;
            }
            (1, 10, 0, cols)
        }
        // Sóng Tím Cyberpunk 30 FPS (foremode=12 Tím, nền Xanh Cyan yếu)
        "wave_cyber" => {
            for i in 0..21 {
                let w1 = (i as f32 * 0.6 - t * 5.2).sin();
                let w2 = (i as f32 * 0.35 + t * 3.1).cos();
                let v = ((w1 * 0.6 + w2 * 0.4) * 0.5 + 0.5) * 6.0;
                cols[i] = v.round().clamp(0.0, 6.0) as u8;
            }
            (12, 5, 1, cols)
        }
        // Tia Laser Quét Ngang 30 FPS (foremode=6 Đỏ Laser, nền Tím đậm)
        "wave_laser" => {
            let head = ((t * 3.0).sin() * 0.5 + 0.5) * 20.0;
            for i in 0..21 {
                let d = (i as f32 - head).abs();
                cols[i] = if d < 1.2 { 6 } else if d < 2.5 { 4 } else if d < 4.0 { 2 } else { 0 };
            }
            (6, 7, 1, cols)
        }
        // Đại Dương Cyan 30 FPS (foremode=10 Cyan, nền Xanh Dương)
        "wave_ocean" => {
            for i in 0..21 {
                let d = (i as f32 - 10.0).abs();
                let v = ((d * 0.7 - t * 5.0).sin() * 0.5 + 0.5) * 6.0;
                cols[i] = v.round().clamp(0.0, 6.0) as u8;
            }
            (10, 6, 1, cols)
        }
        // Xung Nhịp Tim Siêu Mượt 30 FPS (tia xung chạy từ trái -> nổ bùng bên phải ở 30 FPS!)
        "wave_heartbeat_fast" => {
            let ph = t % 2.2;
            if ph < 1.1 {
                let head = (ph / 1.1) * 11.0;
                for i in 0..12 {
                    let d = head - i as f32;
                    if d >= 0.0 && d < 2.8 {
                        // Tạo đỉnh sóng ECG nhọn ở cột 4-6
                        let peak = if i == 5 { 6.0 } else if i == 4 || i == 6 { 4.0 } else { 2.5 };
                        cols[i] = (peak * (1.0 - d / 3.2)).round().clamp(1.0, 6.0) as u8;
                    }
                }
                (12, 10, 0, cols) // Màu tím chạy!
            } else {
                // Trái tim bên phải (cột 10..19) đập 2 nhịp lub-dub!
                let p2 = ph - 1.1;
                let beat = if p2 < 0.25 { 1.0 } else if p2 < 0.45 { 0.4 } else if p2 < 0.75 { 1.0 } else { (1.0 - (p2 - 0.75) / 0.35).max(0.0) };
                // Hình vòm trái tim ở nửa phải (cột 10..19)
                let shape = [2, 5, 6, 5, 4, 5, 6, 5, 3, 1];
                for (k, &h) in shape.iter().enumerate() {
                    cols[10 + k] = ((h as f32) * beat).round().clamp(0.0, 6.0) as u8;
                }
                (6, 7, if beat > 0.5 { 1 } else { 0 }, cols) // Đỏ rực tim + nền tím nhẹ!
            }
        }
        _ => (1, 10, 0, cols),
    }
}

/// Kịch bản 6 pha rõ nét cho hiệu ứng "Dòng tím chạy → Trái Tim Đỏ sáng lên" trên 2.4GHz
fn render_heartbeat_24g_step(step: u32, cfg: &FxConfig) -> Vec<(u8, u8, u8, u8)> {
    let p = boost_rgb(cfg.primary[0], cfg.primary[1], cfg.primary[2], cfg.boost);
    let s = boost_rgb(cfg.secondary[0], cfg.secondary[1], cfg.secondary[2], cfg.boost);
    let phase = step % 6;
    // Pha 0: Caps, A, Z, Win (4 phím đầu ECG)
    // Pha 1: thêm X, S, R, 5 (lên đỉnh sóng ECG!)
    // Pha 2: toàn bộ 11 phím ECG tím sáng rực chạm cửa tim!
    // Pha 3: Dòng tím sáng + TRÁI TIM ĐỎ 21 PHÍM BỪNG SÁNG 100%!
    // Pha 4: Nhịp dịu (Tim đỏ 45%, Tím 60%)
    // Pha 5: Nhịp đập 2 — TRÁI TIM ĐỎ BỪNG SÁNG CỰC ĐẠI 100% + Dòng tím 100%!
    let ecg_upto: usize = match phase {
        0 => 3,
        1 => 7,
        _ => ECG_STEPS.len(),
    };
    let ecg_mul: f32 = match phase {
        4 => 0.55,
        _ => 1.0,
    };
    let heart_mul: f32 = match phase {
        0 | 1 | 2 => 0.0,
        3 | 5 => 1.0,
        _ => 0.42,
    };

    M75_KEYS.iter().map(|k| {
        let li = k.light_index;
        if let Some(pos) = ECG_STEPS.iter().position(|st| st.contains(&li)) {
            if pos < ecg_upto {
                return (li, ((p.0 as f32) * ecg_mul) as u8, ((p.1 as f32) * ecg_mul) as u8, ((p.2 as f32) * ecg_mul) as u8);
            }
        }
        if HEART_KEYS.contains(&li) && heart_mul > 0.0 {
            return (li, ((s.0 as f32) * heart_mul) as u8, ((s.1 as f32) * heart_mul) as u8, ((s.2 as f32) * heart_mul) as u8);
        }
        (li, 0, 0, 0)
    }).collect()
}

/// Dựng 1 khung hình tĩnh "Nhịp tim Tím + Trái Tim Đỏ" đầy đủ (lưu cứng vào bộ nhớ User Light)
pub fn static_heartbeat_frame(primary: [u8; 3], secondary: [u8; 3], boost: bool) -> Vec<(u8, u8, u8, u8)> {
    let p = boost_rgb(primary[0], primary[1], primary[2], boost);
    let s = boost_rgb(secondary[0], secondary[1], secondary[2], boost);
    M75_KEYS.iter().map(|k| {
        let li = k.light_index;
        if HEART_KEYS.contains(&li) {
            (li, s.0, s.1, s.2)
        } else if ECG_STEPS.iter().any(|st| st.contains(&li)) {
            (li, p.0, p.1, p.2)
        } else {
            (li, 0, 0, 0)
        }
    }).collect()
}

/// Render khung hình 81 phím cho toàn bộ hiệu ứng Live Studio FX (dùng trên USB 16 FPS & 2.4GHz Per-Key)
pub fn render_fx_frame(cfg: &FxConfig, t: f32) -> Vec<(u8, u8, u8, u8)> {
    let p = boost_rgb(cfg.primary[0], cfg.primary[1], cfg.primary[2], cfg.boost);
    let s = boost_rgb(cfg.secondary[0], cfg.secondary[1], cfg.secondary[2], cfg.boost);

    match cfg.effect.as_str() {
        "heartbeat" | "wave_heartbeat_fast" => render_heartbeat(t, p, s),
        "aurora" => render_aurora(t, cfg.boost),
        "matrix" => render_matrix(t, cfg.boost),
        "fire" => render_fire(t, cfg.boost),
        "fireworks" => render_fireworks(t, cfg.boost),
        "meteor" => render_meteor(t, p, cfg.boost),
        "cyber_scan" | "wave_cyber" | "wave_laser" => render_cyber_scan(t, p, s),
        "galaxy" => render_galaxy(t, cfg.boost),
        "ocean" | "wave_ocean" => render_ocean(t, cfg.boost),
        "sakura" => render_sakura(t, cfg.boost),
        "police" => render_police(t),
        "prism_wave" | "wave_rainbow" => render_prism_wave(t, cfg.boost),
        _ => render_heartbeat(t, p, s),
    }
}

fn render_heartbeat(t: f32, purple: (u8, u8, u8), red: (u8, u8, u8)) -> Vec<(u8, u8, u8, u8)> {
    let cycle = 3.6_f32;
    let ph = t % cycle;
    let head = if ph < 1.45 { (ph / 1.45) * (ECG_STEPS.len() as f32) } else { ECG_STEPS.len() as f32 };
    let fade_all = if ph > 2.95 { (1.0 - (ph - 2.95) / 0.65).clamp(0.0, 1.0) } else { 1.0 };
    let heart_level = if ph < 1.35 {
        0.0
    } else if ph < 1.55 {
        ((ph - 1.35) / 0.20).clamp(0.0, 1.0)
    } else if ph < 2.00 {
        1.0
    } else if ph < 2.30 {
        1.0 - 0.52 * ((ph - 2.00) / 0.30)
    } else if ph < 2.50 {
        0.48 + 0.52 * ((ph - 2.30) / 0.20)
    } else if ph < 2.95 {
        1.0
    } else {
        fade_all
    };

    M75_KEYS.iter().map(|k| {
        let li = k.light_index;
        if let Some(step_idx) = ECG_STEPS.iter().position(|st| st.contains(&li)) {
            let s_f = step_idx as f32;
            let inten = if ph < 1.45 {
                if head < s_f { 0.0 } else if head - s_f < 1.4 { 1.0 } else { 0.78 }
            } else {
                (0.72 + 0.28 * heart_level) * fade_all
            };
            return (li, ((purple.0 as f32) * inten) as u8, ((purple.1 as f32) * inten) as u8, ((purple.2 as f32) * inten) as u8);
        }
        if HEART_KEYS.contains(&li) {
            let dx = (k.col as f32 - 9.0) * 0.25;
            let dy = (k.row as f32 - 2.6) * 0.35;
            let dist = (dx * dx + dy * dy).sqrt();
            let lv = if ph >= 1.35 && ph < 1.65 {
                (((ph - 1.35) / 0.30) * 2.4 - dist).clamp(0.0, 1.0)
            } else {
                heart_level
            };
            return (li, ((red.0 as f32) * lv) as u8, ((red.1 as f32) * lv) as u8, ((red.2 as f32) * lv) as u8);
        }
        (li, 0, 0, 0)
    }).collect()
}

fn render_aurora(t: f32, boost: bool) -> Vec<(u8, u8, u8, u8)> {
    M75_KEYS.iter().map(|k| {
        let nx = k.col as f32 / 14.0;
        let ny = k.row as f32 / 5.0;
        let w1 = (nx * 4.2 + t * 1.4 + (ny * 2.5 - t * 0.8).sin()).sin() * 0.5 + 0.5;
        let w2 = (nx * 3.0 - t * 1.1 + ny * 3.1).cos() * 0.5 + 0.5;
        let (r, g, b) = boost_rgb((w2 * 150.0 + (1.0 - w1) * 40.0) as u8, (w1 * 245.0 + 10.0) as u8, (140.0 + w2 * 115.0) as u8, boost);
        (k.light_index, r, g, b)
    }).collect()
}

fn render_matrix(t: f32, boost: bool) -> Vec<(u8, u8, u8, u8)> {
    M75_KEYS.iter().map(|k| {
        let speed = 2.6 + ((k.col * 7 + 3) % 5) as f32 * 0.55;
        let offset = ((k.col * 13 + 5) % 11) as f32 * 0.7;
        let drop = (t * speed + offset) % 9.5;
        let dist = drop - k.row as f32;
        let (r, g, b) = if dist >= 0.0 && dist < 0.9 {
            (180, 255, 195)
        } else if dist >= 0.9 && dist < 4.2 {
            let fade = (1.0 - (dist - 0.9) / 3.3).clamp(0.0, 1.0);
            (0, (255.0 * fade) as u8, (35.0 * fade) as u8)
        } else {
            (0, 18, 4)
        };
        let (r, g, b) = if boost && g > 30 { boost_rgb(r, g, b, true) } else { (r, g, b) };
        (k.light_index, r, g, b)
    }).collect()
}

fn render_fire(t: f32, boost: bool) -> Vec<(u8, u8, u8, u8)> {
    M75_KEYS.iter().map(|k| {
        let h = (5.0 - k.row as f32) / 5.0;
        let flick = ((k.col as f32 * 1.9 + t * 5.2).sin() * 0.5 + 0.5) * 0.55
            + ((k.col as f32 * 3.7 - t * 7.8 + k.row as f32).cos() * 0.5 + 0.5) * 0.45;
        let heat = (h * 0.85 + flick * 0.55 - 0.15).clamp(0.0, 1.0);
        let (r, g, b) = if heat > 0.78 {
            (255, (180.0 + (heat - 0.78) * 340.0).min(255.0) as u8, ((heat - 0.78) * 260.0).min(80.0) as u8)
        } else if heat > 0.35 {
            (255, ((heat - 0.35) / 0.43 * 165.0) as u8, 0)
        } else {
            ((heat / 0.35 * 255.0) as u8, 0, 0)
        };
        let (r, g, b) = if boost && heat > 0.25 { boost_rgb(r, g, b, true) } else { (r, g, b) };
        (k.light_index, r, g, b)
    }).collect()
}

fn render_fireworks(t: f32, boost: bool) -> Vec<(u8, u8, u8, u8)> {
    let burst_idx = (t * 0.85) as u32;
    let local_t = (t * 0.85).fract();
    let cx = 2.5 + ((burst_idx.wrapping_mul(5) + 3) % 10) as f32;
    let cy = 1.0 + ((burst_idx.wrapping_mul(3) + 1) % 3) as f32;
    let base_col = hsv_to_rgb(((burst_idx.wrapping_mul(97)) % 360) as f32, 1.0, 1.0);
    let ring_r = local_t * 9.5;
    let fade = (1.0 - local_t).powf(0.8);

    M75_KEYS.iter().map(|k| {
        let d = ((k.col as f32 - cx).powi(2) + ((k.row as f32 - cy) * 1.4).powi(2)).sqrt();
        let ring = (1.0 - (d - ring_r).abs() / 1.8).clamp(0.0, 1.0);
        let core = if local_t < 0.25 && d < 1.2 { 1.0 } else { 0.0 };
        let inten = (ring * fade + core).clamp(0.0, 1.0);
        let (mut r, mut g, mut b) = if core > 0.5 {
            (255, 255, 220)
        } else {
            (((base_col.0 as f32) * inten) as u8, ((base_col.1 as f32) * inten) as u8, ((base_col.2 as f32) * inten) as u8)
        };
        if boost && core <= 0.5 && inten > 0.35 {
            let (br, bg, bb) = boost_rgb(r, g, b, true);
            r = ((br as f32) * inten) as u8;
            g = ((bg as f32) * inten) as u8;
            b = ((bb as f32) * inten) as u8;
        }
        (k.light_index, r, g, b)
    }).collect()
}

fn render_meteor(t: f32, accent: (u8, u8, u8), boost: bool) -> Vec<(u8, u8, u8, u8)> {
    M75_KEYS.iter().map(|k| {
        let diag = k.col as f32 * 0.85 + k.row as f32 * 1.1;
        let mut best = 0.0_f32;
        for m in 0..3 {
            let head = ((t * 7.5 + m as f32 * 6.3) % 22.0) - 2.0;
            let dist = head - diag;
            if dist >= 0.0 && dist < 4.5 {
                best = best.max(1.0 - dist / 4.5);
            }
        }
        let (r, g, b) = if best > 0.82 {
            (255, 255, 255)
        } else {
            (((accent.0 as f32) * best) as u8, ((accent.1 as f32) * best) as u8, ((accent.2 as f32) * best) as u8)
        };
        let (r, g, b) = if boost && best > 0.25 { boost_rgb(r, g, b, true) } else { (r, g, b) };
        (k.light_index, r, g, b)
    }).collect()
}

fn render_cyber_scan(t: f32, p: (u8, u8, u8), s: (u8, u8, u8)) -> Vec<(u8, u8, u8, u8)> {
    let pos1 = ((t * 2.1).sin() * 0.5 + 0.5) * 14.0;
    let pos2 = 14.0 - pos1;
    M75_KEYS.iter().map(|k| {
        let d1 = (1.0 - (k.col as f32 - pos1).abs() / 2.6).clamp(0.0, 1.0);
        let d2 = (1.0 - (k.col as f32 - pos2).abs() / 2.6).clamp(0.0, 1.0);
        (
            k.light_index,
            ((p.0 as f32 * d1 + s.0 as f32 * d2).min(255.0)) as u8,
            ((p.1 as f32 * d1 + s.1 as f32 * d2).min(255.0)) as u8,
            ((p.2 as f32 * d1 + s.2 as f32 * d2).min(255.0)) as u8,
        )
    }).collect()
}

fn render_galaxy(t: f32, boost: bool) -> Vec<(u8, u8, u8, u8)> {
    M75_KEYS.iter().map(|k| {
        let dx = k.col as f32 - 7.0;
        let dy = (k.row as f32 - 2.5) * 1.8;
        let hue = ((dy.atan2(dx).to_degrees() + (dx * dx + dy * dy).sqrt() * 26.0 - t * 140.0).rem_euclid(360.0)) as f32;
        let (r, g, b) = hsv_to_rgb(hue, 0.92, 1.0);
        let (r, g, b) = boost_rgb(r, g, b, boost);
        (k.light_index, r, g, b)
    }).collect()
}

fn render_ocean(t: f32, boost: bool) -> Vec<(u8, u8, u8, u8)> {
    M75_KEYS.iter().map(|k| {
        let dx = k.col as f32 - 7.0;
        let dy = (k.row as f32 - 2.5) * 1.5;
        let w = ((dx * dx + dy * dy).sqrt() * 1.35 - t * 4.2).sin() * 0.5 + 0.5;
        let (r, g, b) = boost_rgb((w * 30.0) as u8, (90.0 + w * 165.0) as u8, (180.0 + w * 75.0) as u8, boost);
        (k.light_index, r, g, b)
    }).collect()
}

fn render_sakura(t: f32, boost: bool) -> Vec<(u8, u8, u8, u8)> {
    M75_KEYS.iter().map(|k| {
        let drift = (k.col as f32 * 0.7 - k.row as f32 * 1.1 + t * 2.1).sin();
        let petal = ((k.col as f32 * 1.5 + k.row as f32 * 2.2 - t * 3.0).cos() * 0.5 + 0.5) * (drift * 0.5 + 0.5);
        let (r, g, b) = if petal > 0.55 {
            (255, (140.0 + petal * 90.0).min(230.0) as u8, (180.0 + petal * 60.0).min(245.0) as u8)
        } else {
            (70, 12, 55)
        };
        let (r, g, b) = if boost && petal > 0.55 { boost_rgb(r, g, b, true) } else { (r, g, b) };
        (k.light_index, r, g, b)
    }).collect()
}

fn render_police(t: f32) -> Vec<(u8, u8, u8, u8)> {
    let phase = ((t * 8.0) as u32) % 8;
    let left_on = matches!(phase, 0 | 2);
    let right_on = matches!(phase, 4 | 6);
    M75_KEYS.iter().map(|k| {
        if k.col < 7 {
            if left_on { (k.light_index, 0, 70, 255) } else { (k.light_index, 0, 0, 25) }
        } else if k.col == 7 {
            if left_on || right_on { (k.light_index, 255, 255, 255) } else { (k.light_index, 20, 20, 20) }
        } else {
            if right_on { (k.light_index, 255, 0, 15) } else { (k.light_index, 25, 0, 0) }
        }
    }).collect()
}

fn render_prism_wave(t: f32, boost: bool) -> Vec<(u8, u8, u8, u8)> {
    M75_KEYS.iter().map(|k| {
        let hue = ((k.col as f32 * 22.0 + k.row as f32 * 18.0 - t * 150.0).rem_euclid(360.0)) as f32;
        let (r, g, b) = hsv_to_rgb(hue, 1.0, 1.0);
        let (r, g, b) = boost_rgb(r, g, b, boost);
        (k.light_index, r, g, b)
    }).collect()
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let c = v * s;
    let x = c * (1.0 - (((h / 60.0) % 2.0) - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h as u32) / 60 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (((r + m) * 255.0) as u8, ((g + m) * 255.0) as u8, ((b + m) * 255.0) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heartbeat_ecg_and_heart_phases_work() {
        let cfg = FxConfig::default();
        let f1 = render_fx_frame(&cfg, 0.5);
        assert_eq!(f1.len(), 81);
        let caps = f1.iter().find(|x| x.0 == 55).unwrap();
        assert!(caps.3 > 150);
        let heart_j = f1.iter().find(|x| x.0 == 62).unwrap();
        assert_eq!((heart_j.1, heart_j.2, heart_j.3), (0, 0, 0));

        let f2 = render_fx_frame(&cfg, 1.7);
        let heart_j2 = f2.iter().find(|x| x.0 == 62).unwrap();
        assert_eq!(heart_j2.1, 255);

        // Kiểm tra kịch bản 6 pha 2.4GHz: pha 0 chỉ sáng ECG đầu, pha 3 sáng cả Trái tim đỏ
        let s0 = render_heartbeat_24g_step(0, &cfg);
        assert_eq!(s0.iter().find(|x| x.0 == 62).unwrap().1, 0);
        let s3 = render_heartbeat_24g_step(3, &cfg);
        assert_eq!(s3.iter().find(|x| x.0 == 62).unwrap().1, 255);
    }

    #[test]
    fn all_effects_and_30fps_waves_work() {
        let effects = [
            "heartbeat", "aurora", "matrix", "fire", "fireworks", "meteor",
            "cyber_scan", "galaxy", "ocean", "sakura", "police", "prism_wave",
            "wave_rainbow", "wave_cyber", "wave_laser", "wave_ocean", "wave_heartbeat_fast",
        ];
        for eff in effects {
            let mut cfg = FxConfig::default();
            cfg.effect = eff.into();
            assert_eq!(render_fx_frame(&cfg, 1.25).len(), 81);
            if is_wave_30fps_effect(eff) {
                let (_, _, _, cols) = render_24g_wave(eff, 1.25);
                assert!(cols.iter().all(|&h| h <= 6));
            }
        }
    }
}
