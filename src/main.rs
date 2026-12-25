mod ambilight;
mod audio;
mod fx_engine;
mod hid;
mod json_mini;
mod keymap_data;
mod protocol;
mod server;
mod webview;

use std::env;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::ambilight::ProEngine;
use crate::audio::MusicEngine;
use crate::fx_engine::FxEngine;
use crate::hid::{DeviceStatus, M75Device};
use crate::protocol::ConnMode;
use crate::server::{start_server, AppContext};

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut port: u16 = 17575;
    let mut headless = false;
    let mut browser_only = false;
    let mut local_only = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--headless" | "--server" => headless = true,
            "--browser" => browser_only = true,
            "--local-only" => local_only = true,
            "--port" if i + 1 < args.len() => {
                port = args[i + 1].parse().unwrap_or(17575);
                i += 1;
            }
            "--help" | "-h" => {
                println!("M75 Studio v1.1.2 — XINMENG M75 Configurator & Pro RGB Studio");
                println!("Cách dùng: m75-studio [--port 17575] [--headless] [--browser] [--local-only]");
                return;
            }
            _ => {}
        }
        i += 1;
    }

    let device = Arc::new(Mutex::new(M75Device::new()));
    let status_snap = Arc::new(Mutex::new(DeviceStatus::default()));
    {
        let mut d = device.lock().unwrap();
        let st = d.detect_and_open();
        *status_snap.lock().unwrap() = st.clone();
        eprintln!("[M75 Studio] Thiết bị: {:?} ({}) pin={:?}", st.mode, st.path, st.battery);
    }

    let music = Arc::new(MusicEngine::new());
    music.start(device.clone());

    let fx = Arc::new(FxEngine::new());
    fx.start(device.clone());

    let pro = Arc::new(ProEngine::new());
    pro.start(device.clone());

    // Hotplug thông minh: chỉ quét mỗi 3s khi mất kết nối, còn khi đã nối 2.4G chỉ hỏi pin mỗi 25s (và KHÔNG tranh ACK khi FX/Music đang chạy)
    let dev_hotplug = device.clone();
    let snap_hotplug = status_snap.clone();
    let fx_hotplug = fx.clone();
    let mus_hotplug = music.clone();
    thread::spawn(move || {
        let mut tick = 0u32;
        loop {
            thread::sleep(Duration::from_secs(3));
            tick = tick.wrapping_add(1);
            let cur_mode = snap_hotplug.lock().map(|s| s.mode).unwrap_or(ConnMode::Disconnected);
            let busy = fx_hotplug.is_enabled() || mus_hotplug.config.lock().map(|m| m.enabled).unwrap_or(false);
            if busy && cur_mode != ConnMode::Disconnected {
                continue;
            }
            if cur_mode == ConnMode::Disconnected || tick % 8 == 0 {
                if let Ok(mut d) = dev_hotplug.lock() {
                    let st = d.detect_and_open();
                    if let Ok(mut s) = snap_hotplug.lock() {
                        *s = st;
                    }
                }
            }
        }
    });

    let ctx = Arc::new(AppContext::new(device, status_snap, music, fx, pro, port));
    let bind = if local_only {
        format!("127.0.0.1:{}", port)
    } else {
        format!("0.0.0.0:{}", port)
    };

    if let Err(e) = start_server(ctx.clone(), &bind) {
        eprintln!("[M75 Studio] Lỗi khởi tạo server: {}", e);
        std::process::exit(1);
    }

    let local_url = format!("http://127.0.0.1:{}", port);
    let lan_url = format!("http://{}:{}", server::get_lan_ip(), port);
    eprintln!("[M75 Studio] Đang chạy tại {} (Mobile LAN Bridge: {})", local_url, lan_url);

    if headless {
        loop {
            thread::sleep(Duration::from_secs(60));
        }
    }

    if !browser_only && webview::open_native_window(&local_url, "M75 Studio — XINMENG M75 Pro Control") {
        return;
    }

    webview::open_browser_fallback(&local_url);
    loop {
        thread::sleep(Duration::from_secs(60));
    }
}
