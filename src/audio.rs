// Bộ bắt âm thanh Linux (PulseAudio/PipeWire monitor) + Radix-2 FFT 19 băng tần cho Nhảy Theo Nhạc.

use std::f32::consts::PI;
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::thread;
use std::time::{Duration, Instant};

use crate::hid::M75Device;
use crate::keymap_data::M75_KEYS;

#[derive(Clone, Debug)]
pub struct MusicConfig {
    pub enabled: bool,
    pub foremode: u8,        // 1=GYR, 2=Rainbow, 3=RevRainbow, 4=Gradient, 5=Spectrum, 6=White, 7=Red, 8=Orange, 9=Yellow, 10=Blue, 11=Green
    pub backmode: u8,        // 0=Off, 1..4=Multi, 6..11=Mono
    pub back_brightness: u8, // 0..100 (chuẩn slider Windows 0x433c3a)
    pub amplitude: f32,      // 0.3..3.0 (độ nhạy)
    pub agc: bool,           // Tự cân bằng âm lượng
    pub source: String,      // "monitor" hoặc "mic"
}

impl Default for MusicConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            foremode: 2,
            backmode: 0,
            back_brightness: 80,
            amplitude: 1.35,
            agc: true,
            source: "monitor".into(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct MusicTelemetry {
    pub bands: [u8; 19], // 0..100 cho UI visualizer
    pub peak: u8,
    pub beat: bool,
    pub backend: String,
}

impl Default for MusicTelemetry {
    fn default() -> Self {
        Self { bands: [0; 19], peak: 0, beat: false, backend: "idle".into() }
    }
}

pub struct MusicEngine {
    pub config: Arc<Mutex<MusicConfig>>,
    pub telemetry: Arc<Mutex<MusicTelemetry>>,
    running: Arc<AtomicBool>,
}

impl MusicEngine {
    pub fn new() -> Self {
        Self {
            config: Arc::new(Mutex::new(MusicConfig::default())),
            telemetry: Arc::new(Mutex::new(MusicTelemetry::default())),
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
            let mut child: Option<Child> = None;
            let mut active_src = String::new();
            let mut smooth = [0.0f32; 19];
            let mut agc_env = 0.08f32;
            let mut last_send = Instant::now();
            let mut prev_enabled = false;
            let mut pcm_bytes = vec![0u8; 512 * 2]; // 512 samples * s16le

            while run.load(Ordering::Relaxed) {
                let c = cfg.lock().unwrap().clone();
                if !c.enabled {
                    if prev_enabled {
                        kill_child(&mut child);
                        if let Ok(mut d) = device.lock() {
                            let _ = d.exit_music();
                        }
                        if let Ok(mut t) = tele.lock() {
                            *t = MusicTelemetry::default();
                        }
                        prev_enabled = false;
                    }
                    thread::sleep(Duration::from_millis(80));
                    continue;
                }
                prev_enabled = true;

                if child.is_none() || active_src != c.source {
                    kill_child(&mut child);
                    active_src = c.source.clone();
                    let (ch, backend_name) = spawn_audio_capture(&active_src);
                    child = ch;
                    if let Ok(mut t) = tele.lock() {
                        t.backend = backend_name;
                    }
                }

                let mut samples = [0.0f32; 512];
                let mut got_audio = false;
                if let Some(ch) = child.as_mut() {
                    if let Some(stdout) = ch.stdout.as_mut() {
                        if stdout.read_exact(&mut pcm_bytes).is_ok() {
                            for i in 0..512 {
                                let lo = pcm_bytes[i * 2] as i16;
                                let hi = (pcm_bytes[i * 2 + 1] as i16) << 8;
                                samples[i] = ((lo & 0xFF) | hi) as f32 / 32768.0;
                            }
                            got_audio = true;
                        } else {
                            kill_child(&mut child);
                        }
                    }
                }

                if !got_audio {
                    thread::sleep(Duration::from_millis(40));
                    continue;
                }

                let raw_bands = compute_19_bands(&samples);
                let frame_max = raw_bands.iter().cloned().fold(0.0f32, f32::max);
                if c.agc {
                    if frame_max > agc_env {
                        agc_env = agc_env * 0.85 + frame_max * 0.15;
                    } else {
                        agc_env = (agc_env * 0.992).max(0.03);
                    }
                } else {
                    agc_env = 0.25;
                }

                let norm = (c.amplitude / agc_env.max(0.02)).min(35.0);
                let mut ui_bands = [0u8; 19];
                let mut cols21 = [0u8; 21];
                let mut bass_sum = 0.0f32;

                for i in 0..19 {
                    let target = (raw_bands[i] * norm).clamp(0.0, 1.0);
                    if target > smooth[i] {
                        smooth[i] = smooth[i] * 0.35 + target * 0.65;
                    } else {
                        smooth[i] = smooth[i] * 0.78 + target * 0.22;
                    }
                    ui_bands[i] = (smooth[i] * 100.0).round() as u8;
                    if i < 4 { bass_sum += smooth[i]; }
                }
                // Nén 19 băng tần FFT khớp đúng 15 cột vật lý (0..14) của bàn phím M75 75%
                for c_idx in 0..15 {
                    let b_idx = (c_idx * 18) / 14;
                    cols21[c_idx] = (smooth[b_idx] * 6.0).round().clamp(0.0, 6.0) as u8;
                }
                let beat = bass_sum > 2.3;
                let peak = *ui_bands.iter().max().unwrap_or(&0);

                if let Ok(mut t) = tele.lock() {
                    t.bands = ui_bands;
                    t.peak = peak;
                    t.beat = beat;
                }

                // Giới hạn tần số gửi HID ~25 FPS để tối ưu băng thông 2.4GHz không gây lag phím
                if last_send.elapsed() >= Duration::from_millis(38) {
                    last_send = Instant::now();
                    let usb_colors = render_usb_music_frame(&cols21, c.foremode, c.backmode, c.back_brightness, beat);
                    if let Ok(mut d) = device.lock() {
                        let _ = d.send_music_frame(c.foremode, c.backmode, c.back_brightness, &cols21, &usb_colors);
                    }
                }
            }
            kill_child(&mut child);
        });
    }
}

fn kill_child(child: &mut Option<Child>) {
    if let Some(mut c) = child.take() {
        let _ = c.kill();
        let _ = c.wait();
    }
}

fn spawn_audio_capture(source: &str) -> (Option<Child>, String) {
    let dev_arg = if source == "mic" { "@DEFAULT_SOURCE@" } else { "@DEFAULT_MONITOR@" };
    // Ưu tiên parec (PulseAudio / PipeWire-Pulse) vì hoạt động mượt trên cả EndeavourOS, Arch, Ubuntu, Fedora
    if let Ok(ch) = Command::new("parec")
        .args(["--format=s16le", "--rate=44100", "--channels=1", "--latency-msec=20", "-d", dev_arg])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    {
        return (Some(ch), format!("parec ({})", source));
    }
    // Fallback sang pw-cat (PipeWire native)
    if let Ok(ch) = Command::new("pw-cat")
        .args(["--record", "--format=s16", "--rate=44100", "--channels=1", "-"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    {
        return (Some(ch), "pw-cat".into());
    }
    (None, "no-audio-daemon".into())
}

/// Radix-2 FFT 512 điểm (Hanning window) -> 19 băng tần logarit (40Hz..14kHz)
pub fn compute_19_bands(samples: &[f32; 512]) -> [f32; 19] {
    const N: usize = 512;
    let mut re = [0.0f32; N];
    let mut im = [0.0f32; N];
    for i in 0..N {
        let w = 0.5 * (1.0 - (2.0 * PI * i as f32 / (N - 1) as f32).cos());
        re[i] = samples[i] * w;
    }

    // Bit-reversal
    let mut j = 0usize;
    for i in 1..N {
        let mut bit = N >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
        }
    }

    // Cooley-Tukey butterflies
    let mut len = 2;
    while len <= N {
        let half = len >> 1;
        let ang = -2.0 * PI / len as f32;
        let (wlen_r, wlen_i) = (ang.cos(), ang.sin());
        for start in (0..N).step_by(len) {
            let (mut wr, mut wi) = (1.0f32, 0.0f32);
            for k in 0..half {
                let u_r = re[start + k];
                let u_i = im[start + k];
                let v_r = re[start + k + half] * wr - im[start + k + half] * wi;
                let v_i = re[start + k + half] * wi + im[start + k + half] * wr;
                re[start + k] = u_r + v_r;
                im[start + k] = u_i + v_i;
                re[start + k + half] = u_r - v_r;
                im[start + k + half] = u_i - v_i;
                let nwr = wr * wlen_r - wi * wlen_i;
                wi = wr * wlen_i + wi * wlen_r;
                wr = nwr;
            }
        }
        len <<= 1;
    }

    // Gom 19 dải tần từ bin 1 (~86Hz) đến bin 180 (~15.5kHz) theo thang logarit
    const EDGES: [usize; 20] = [1, 2, 3, 4, 5, 6, 8, 10, 13, 17, 22, 29, 38, 49, 63, 81, 104, 132, 165, 200];
    let mut bands = [0.0f32; 19];
    for b in 0..19 {
        let lo = EDGES[b];
        let hi = EDGES[b + 1].max(lo + 1);
        let mut sum = 0.0f32;
        for bin in lo..hi {
            sum += (re[bin] * re[bin] + im[bin] * im[bin]).sqrt();
        }
        let avg = sum / ((hi - lo) as f32 * (N as f32 * 0.25));
        // Nâng nhẹ dải treble để cột bên phải cân bằng trực quan hơn
        let tilt = 1.0 + (b as f32) * 0.08;
        bands[b] = (avg * tilt).sqrt();
    }
    bands
}

/// Dựng bảng màu Per-Key cho USB Wired từ 15 cột nhạc (6 hàng x 15 cột phím M75)
pub fn render_usb_music_frame(
    cols: &[u8; 21],
    foremode: u8,
    backmode: u8,
    back_bright: u8,
    beat: bool,
) -> Vec<(u8, u8, u8, u8)> {
    let bg_scale = (back_bright.min(100) as f32) / 100.0 * 0.32;
    let bg = match backmode {
        0 => (0, 0, 0),
        6 => (255, 255, 255),
        7 => (255, 35, 50),
        8 => (255, 130, 15),
        9 => (255, 225, 20),
        10 => (35, 110, 255),
        11 => (16, 235, 115),
        1 => (20, 220, 100),
        2 | 3 => (140, 60, 255),
        4 => (6, 210, 240),
        _ => (0, 0, 0),
    };
    let bg_rgb = (
        (bg.0 as f32 * bg_scale) as u8,
        (bg.1 as f32 * bg_scale) as u8,
        (bg.2 as f32 * bg_scale) as u8,
    );

    M75_KEYS
        .iter()
        .map(|k| {
            let col_idx = (k.col as usize).min(14);
            let h = cols[col_idx]; // 0..6
            let row_from_bottom = 5u8.saturating_sub(k.row); // 0 ở đáy, 5 ở đỉnh
            if h > row_from_bottom {
                let (r, g, b) = band_color(foremode, col_idx, row_from_bottom, beat);
                (k.light_index, r, g, b)
            } else {
                (k.light_index, bg_rgb.0, bg_rgb.1, bg_rgb.2)
            }
        })
        .collect()
}

fn band_color(foremode: u8, col: usize, height: u8, beat: bool) -> (u8, u8, u8) {
    match foremode {
        1 => match height {
            0..=1 => (16, 235, 110),
            2..=3 => (250, 215, 20),
            _ => (255, 40, 60),
        },
        2 => hsv_to_rgb((col as f32 * 24.0) % 360.0, 1.0, 1.0),
        3 => hsv_to_rgb(((14 - col.min(14)) as f32 * 24.0) % 360.0, 1.0, 1.0),
        4 => hsv_to_rgb((270.0 + height as f32 * 18.0) % 360.0, 0.92, 1.0),
        5 => hsv_to_rgb(((col as f32 * 20.0) + if beat { 45.0 } else { 0.0 }) % 360.0, 1.0, 1.0),
        6 => (255, 255, 255),
        7 => (255, 24, 48),
        8 => (255, 130, 20),
        9 => (255, 225, 20),
        10 => (35, 130, 255),
        11 => (16, 235, 125),
        _ => hsv_to_rgb((col as f32 * 24.0) % 360.0, 1.0, 1.0),
    }
}

pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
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
    fn fft_detects_sine_wave_peak() {
        let mut s = [0.0f32; 512];
        // Sóng sin 1kHz -> nằm vào giữa phổ tần
        for i in 0..512 {
            s[i] = (2.0 * PI * 1000.0 * i as f32 / 44100.0).sin();
        }
        let bands = compute_19_bands(&s);
        let max_val = bands.iter().cloned().fold(0.0f32, f32::max);
        assert!(max_val > 0.2, "expected clear FFT peak, got {}", max_val);
    }
}
