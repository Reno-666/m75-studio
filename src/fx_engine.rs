// Live Studio FX Engine — 12 hiệu ứng hoạt ảnh Per-Key thời gian thực cho XINMENG M75
// Bao gồm hiệu ứng đặc biệt "Nhịp tim Tím chạy → Trái Tim Đỏ bừng sáng" (ECG Heartbeat) và 11 hiệu ứng cao cấp khác.

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::thread;
use std::time::{Duration, Instant};

use crate::hid::M75Device;
use crate::keymap_data::M75_KEYS;
use crate::protocol::{boost_rgb, ConnMode};

// Đường chạy sóng điện tâm đồ ECG màu tím (từ trái sang phải đúng theo bản đồ phím M75)
// Mỗi bước gồm 1 hoặc 2 light_index chạy nối tiếp: Caps -> A -> (Z,Win) -> X -> S -> R -> 5 -> T -> F -> G
const ECG_STEPS: &[&[u8]] = &[
    &[55],       // Caps
    &[56],       // A
    &[74, 92],   // Z + Win_L (đáy sóng Q)
    &[75],       // X
    &[57],       // S
    &[41],       // R
    &[24],       // 5 (đỉnh sóng R)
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
    96,                                 // Hàng 5: Fn (đỉnh nhọn dưới)
];

#[derive(Clone, Debug)]
pub struct FxConfig {
    pub enabled: bool,
    pub effect: String,         // heartbeat | aurora | matrix | fire | fireworks | meteor | cyber_scan | galaxy | ocean | sakura | police | prism_wave
    pub speed: u8,              // 1..5
    pub brightness: u8,         // 1..5
    pub primary: [u8; 3],       // Màu chính (mặc định tím hồng 230,0,255)
    pub secondary: [u8; 3],     // Màu phụ (mặc định đỏ tim 255,0,20)
    pub boost: bool,            // Luminance Boost tối đa độ chói RGB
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

#[derive(Clone, Debug, Default)]
pub struct FxTelemetry {
    pub keys: Vec<(u8, u8, u8, u8)>, // (light_index, r, g, b)
}

pub struct FxEngine {
    pub config: Arc<Mutex<FxConfig>>,
    pub telemetry: Arc<Mutex<FxTelemetry>>,
    running: Arc<AtomicBool>,
}

impl FxEngine {
    pub fn new() -> Self {
        Self {
            config: Arc::new(Mutex::new(FxConfig::default())),
            telemetry: Arc::new(Mutex::new(FxTelemetry::default())),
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
            let mut was_enabled = false;
            let mut last_brightness = 5u8;
            let mut prev_buf: Option<[u8; 576]> = None;
            let start_time = Instant::now();

            while run.load(Ordering::Relaxed) {
                let c = cfg.lock().unwrap().clone();
                if !c.enabled {
                    was_enabled = false;
                    prev_buf = None;
                    thread::sleep(Duration::from_millis(80));
                    continue;
                }

                let mode = device.lock().map(|d| d.status.mode).unwrap_or(ConnMode::Disconnected);
                if (!was_enabled || last_brightness != c.brightness) && mode == ConnMode::Wireless24G {
                    if let Ok(mut d) = device.lock() {
                        let _ = d.begin_fx_24g(c.brightness);
                    }
                    prev_buf = None;
                    last_brightness = c.brightness;
                }
                was_enabled = true;

                let speed_mul = 0.45 + (c.speed.clamp(1, 5) as f32) * 0.28;
                let t = start_time.elapsed().as_secs_f32() * speed_mul;
                let frame = render_fx_frame(&c, t);

                if let Ok(mut tl) = tele.lock() {
                    tl.keys = frame.clone();
                }

                if let Ok(mut d) = device.lock() {
                    let _ = d.send_fx_frame(&mut prev_buf, &frame);
                }

                // shortcut: USB chạy 18 FPS trên RAM (04 20); 2.4GHz pacing ~7-8 FPS với Delta Chunk để không nghẽn sóng gõ phím
                let interval_ms = match mode {
                    ConnMode::UsbWired => 55,
                    ConnMode::Wireless24G => 130,
                    _ => 80,
                };
                thread::sleep(Duration::from_millis(interval_ms));
            }
        });
    }
}

/// Dựng 1 khung hình tĩnh "Nhịp tim Tím + Trái Tim Đỏ" đầy đủ (tiện để lưu cứng vào bộ nhớ User Light)
pub fn static_heartbeat_frame(primary: [u8; 3], secondary: [u8; 3], boost: bool) -> Vec<(u8, u8, u8, u8)> {
    let p = boost_rgb(primary[0], primary[1], primary[2], boost);
    let s = boost_rgb(secondary[0], secondary[1], secondary[2], boost);
    let mut out = Vec::with_capacity(M75_KEYS.len());
    for k in M75_KEYS {
        let li = k.light_index;
        let is_ecg = ECG_STEPS.iter().any(|st| st.contains(&li));
        let is_heart = HEART_KEYS.contains(&li);
        if is_heart {
            out.push((li, s.0, s.1, s.2));
        } else if is_ecg {
            out.push((li, p.0, p.1, p.2));
        } else {
            out.push((li, 0, 0, 0));
        }
    }
    out
}

/// Render khung hình 81 phím cho 12 hiệu ứng Live Studio FX tại thời điểm `t` (giây đã nhân tốc độ)
pub fn render_fx_frame(cfg: &FxConfig, t: f32) -> Vec<(u8, u8, u8, u8)> {
    let p = boost_rgb(cfg.primary[0], cfg.primary[1], cfg.primary[2], cfg.boost);
    let s = boost_rgb(cfg.secondary[0], cfg.secondary[1], cfg.secondary[2], cfg.boost);

    match cfg.effect.as_str() {
        "heartbeat" => render_heartbeat(t, p, s),
        "aurora" => render_aurora(t, cfg.boost),
        "matrix" => render_matrix(t, cfg.boost),
        "fire" => render_fire(t, cfg.boost),
        "fireworks" => render_fireworks(t, cfg.boost),
        "meteor" => render_meteor(t, p, cfg.boost),
        "cyber_scan" => render_cyber_scan(t, p, s),
        "galaxy" => render_galaxy(t, cfg.boost),
        "ocean" => render_ocean(t, cfg.boost),
        "sakura" => render_sakura(t, cfg.boost),
        "police" => render_police(t),
        "prism_wave" => render_prism_wave(t, cfg.boost),
        _ => render_heartbeat(t, p, s),
    }
}

/// Hiệu ứng #1: Dòng tia màu tím chạy dọc đường ECG từ trái → phải rồi Trái Tim Đỏ bừng sáng đập 2 nhịp (lub-dub)
fn render_heartbeat(t: f32, purple: (u8, u8, u8), red: (u8, u8, u8)) -> Vec<(u8, u8, u8, u8)> {
    // Chu kỳ 3.6 giây:
    // [0.00 .. 1.45]: Tia màu tím chạy qua 10 bước ECG (mỗi bước sáng rực và giữ lại vệt sáng đẹp)
    // [1.45 .. 2.00]: Nhịp đập 1 (Lub) — Trái tim đỏ bừng sáng từ tâm ra 100%, tia tím giữ sáng
    // [2.00 .. 2.35]: Dịu nhẹ xuống 45%
    // [2.35 .. 2.95]: Nhịp đập 2 (Dub) — Trái tim đỏ sáng bừng mạnh 100% kèm hào quang nhẹ
    // [2.95 .. 3.60]: Toàn bộ dòng tím + trái tim từ từ mờ dần (fade out) về 0 cho vòng mới
    let cycle = 3.6_f32;
    let ph = t % cycle;

    let head = if ph < 1.45 {
        (ph / 1.45) * (ECG_STEPS.len() as f32)
    } else {
        ECG_STEPS.len() as f32
    };

    let fade_all = if ph > 2.95 {
        (1.0 - (ph - 2.95) / 0.65).clamp(0.0, 1.0)
    } else {
        1.0
    };

    // Cường độ sáng Trái Tim Đỏ theo pha
    let heart_level = if ph < 1.35 {
        0.0
    } else if ph < 1.55 {
        // Bừng sáng nhanh khi tia tím chạm vào tim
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

    let mut out = Vec::with_capacity(M75_KEYS.len());
    for k in M75_KEYS {
        let li = k.light_index;

        // Kiểm tra có thuộc đường ECG tím không
        let ecg_step = ECG_STEPS.iter().position(|st| st.contains(&li));
        if let Some(step_idx) = ecg_step {
            let s_f = step_idx as f32;
            let inten = if ph < 1.45 {
                if head < s_f {
                    0.0
                } else {
                    let dist = head - s_f;
                    // Đầu tia sáng 100%, thân đường đã đi qua giữ sáng rực 78% để rõ nét hình sóng nhịp tim
                    if dist < 1.4 { 1.0 } else { 0.78 }
                }
            } else {
                // Giữ đường tím sáng nhẹ hài hòa khi tim đang đập rồi mờ cùng lúc
                (0.72 + 0.28 * heart_level) * fade_all
            };
            out.push((
                li,
                ((purple.0 as f32) * inten) as u8,
                ((purple.1 as f32) * inten) as u8,
                ((purple.2 as f32) * inten) as u8,
            ));
            continue;
        }

        // Kiểm tra có thuộc Trái Tim Đỏ không
        if HEART_KEYS.contains(&li) {
            // Hiệu ứng sóng bừng sáng từ tâm trái tim (col ~ 9, row ~ 2.6)
            let dx = (k.col as f32 - 9.0) * 0.25;
            let dy = (k.row as f32 - 2.6) * 0.35;
            let dist = (dx * dx + dy * dy).sqrt();
            let local_boost = if ph >= 1.35 && ph < 1.65 {
                let wave = ((ph - 1.35) / 0.30) * 2.4;
                (wave - dist).clamp(0.0, 1.0)
            } else {
                heart_level
            };
            let lv = local_boost.clamp(0.0, 1.0);
            out.push((
                li,
                ((red.0 as f32) * lv) as u8,
                ((red.1 as f32) * lv) as u8,
                ((red.2 as f32) * lv) as u8,
            ));
            continue;
        }

        // Nền tối sâu để dòng tím & trái tim đỏ nổi bật tuyệt đối (chỉ nhấp nháy hào quang siêu nhẹ quanh tim ở đỉnh nhịp 2)
        out.push((li, 0, 0, 0));
    }
    out
}

fn render_aurora(t: f32, boost: bool) -> Vec<(u8, u8, u8, u8)> {
    M75_KEYS.iter().map(|k| {
        let nx = k.col as f32 / 14.0;
        let ny = k.row as f32 / 5.0;
        let w1 = (nx * 4.2 + t * 1.4 + (ny * 2.5 - t * 0.8).sin()).sin() * 0.5 + 0.5;
        let w2 = (nx * 3.0 - t * 1.1 + ny * 3.1).cos() * 0.5 + 0.5;
        let r = (w2 * 150.0 + (1.0 - w1) * 40.0) as u8;
        let g = (w1 * 245.0 + 10.0) as u8;
        let b = (140.0 + w2 * 115.0) as u8;
        let (r, g, b) = boost_rgb(r, g, b, boost);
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
            (180, 255, 195) // Đầu giọt trắng xanh chói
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
        let h = (5.0 - k.row as f32) / 5.0; // Đáy = 1.0, đỉnh = 0.0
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
    // 2 quả pháo hoa luân phiên nổ ở 2 vị trí giả ngẫu nhiên trên bàn phím
    let burst_idx = (t * 0.85) as u32;
    let local_t = (t * 0.85).fract();
    let cx = 2.5 + ((burst_idx.wrapping_mul(5) + 3) % 10) as f32;
    let cy = 1.0 + ((burst_idx.wrapping_mul(3) + 1) % 3) as f32;
    let hue = ((burst_idx.wrapping_mul(97)) % 360) as f32;
    let base_col = hsv_to_rgb(hue, 1.0, 1.0);
    let ring_r = local_t * 9.5;
    let fade = (1.0 - local_t).powf(0.8);

    M75_KEYS.iter().map(|k| {
        let dx = k.col as f32 - cx;
        let dy = (k.row as f32 - cy) * 1.4;
        let d = (dx * dx + dy * dy).sqrt();
        let ring = (1.0 - (d - ring_r).abs() / 1.8).clamp(0.0, 1.0);
        let core = if local_t < 0.25 && d < 1.2 { 1.0 } else { 0.0 };
        let inten = (ring * fade + core).clamp(0.0, 1.0);
        let mut r = ((base_col.0 as f32) * inten) as u8;
        let mut g = ((base_col.1 as f32) * inten) as u8;
        let mut b = ((base_col.2 as f32) * inten) as u8;
        if core > 0.5 {
            r = 255; g = 255; b = 220;
        } else if boost && inten > 0.35 {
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
            (
                ((accent.0 as f32) * best) as u8,
                ((accent.1 as f32) * best) as u8,
                ((accent.2 as f32) * best) as u8,
            )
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
        let r = ((p.0 as f32 * d1 + s.0 as f32 * d2).min(255.0)) as u8;
        let g = ((p.1 as f32 * d1 + s.1 as f32 * d2).min(255.0)) as u8;
        let b = ((p.2 as f32 * d1 + s.2 as f32 * d2).min(255.0)) as u8;
        (k.light_index, r, g, b)
    }).collect()
}

fn render_galaxy(t: f32, boost: bool) -> Vec<(u8, u8, u8, u8)> {
    M75_KEYS.iter().map(|k| {
        let dx = k.col as f32 - 7.0;
        let dy = (k.row as f32 - 2.5) * 1.8;
        let ang = dy.atan2(dx);
        let rad = (dx * dx + dy * dy).sqrt();
        let hue = ((ang.to_degrees() + rad * 26.0 - t * 140.0).rem_euclid(360.0)) as f32;
        let (r, g, b) = hsv_to_rgb(hue, 0.92, 1.0);
        let (r, g, b) = boost_rgb(r, g, b, boost);
        (k.light_index, r, g, b)
    }).collect()
}

fn render_ocean(t: f32, boost: bool) -> Vec<(u8, u8, u8, u8)> {
    M75_KEYS.iter().map(|k| {
        let dx = k.col as f32 - 7.0;
        let dy = (k.row as f32 - 2.5) * 1.5;
        let d = (dx * dx + dy * dy).sqrt();
        let w = (d * 1.35 - t * 4.2).sin() * 0.5 + 0.5;
        let r = (w * 30.0) as u8;
        let g = (90.0 + w * 165.0) as u8;
        let b = (180.0 + w * 75.0) as u8;
        let (r, g, b) = boost_rgb(r, g, b, boost);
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
        // Pha 1 (t=0.5s): tia tím đang chạy qua phần ECG, trái tim đỏ chưa sáng
        let f1 = render_fx_frame(&cfg, 0.5);
        assert_eq!(f1.len(), 81);
        let caps = f1.iter().find(|x| x.0 == 55).unwrap();
        assert!(caps.3 > 150, "Phím Caps (ECG đầu) phải sáng tím ở pha 1");
        let heart_j = f1.iter().find(|x| x.0 == 62).unwrap();
        assert_eq!((heart_j.1, heart_j.2, heart_j.3), (0, 0, 0), "Trái tim chưa sáng ở t=0.5s");

        // Pha 2 (t=1.7s): Trái tim đỏ bừng sáng 100%
        let f2 = render_fx_frame(&cfg, 1.7);
        let heart_j2 = f2.iter().find(|x| x.0 == 62).unwrap();
        assert_eq!(heart_j2.1, 255, "Trái tim đỏ phải bừng sáng cực đại ở pha 2");
    }

    #[test]
    fn all_12_effects_render_81_keys() {
        let effects = [
            "heartbeat", "aurora", "matrix", "fire", "fireworks", "meteor",
            "cyber_scan", "galaxy", "ocean", "sakura", "police", "prism_wave",
        ];
        for eff in effects {
            let mut cfg = FxConfig::default();
            cfg.effect = eff.into();
            let frame = render_fx_frame(&cfg, 1.25);
            assert_eq!(frame.len(), 81, "Effect {} phải trả đủ 81 phím", eff);
        }
    }
}
