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
use crate::hid::M75Device;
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
                println!("M75 Studio v1.1.0 — XINMENG M75 Configurator & Pro RGB Studio");
                println!("Cách dùng: m75-studio [--port 17575] [--headless] [--browser] [--local-only]");
                return;
            }
            _ => {}
        }
        i += 1;
    }

    let device = Arc::new(Mutex::new(M75Device::new()));
    {
        let mut d = device.lock().unwrap();
        let st = d.detect_and_open();
        eprintln!("[M75 Studio] Thiết bị: {:?} ({}) pin={:?}", st.mode, st.path, st.battery);
    }

    // Luồng quét hotplug USB / 2.4GHz / Bluetooth mỗi 3 giây
    let dev_hotplug = device.clone();
    thread::spawn(move || loop {
        thread::sleep(Duration::from_secs(3));
        if let Ok(mut d) = dev_hotplug.lock() {
            d.detect_and_open();
        }
    });

    let music = Arc::new(MusicEngine::new());
    music.start(device.clone());

    let fx = Arc::new(FxEngine::new());
    fx.start(device.clone());

    let pro = Arc::new(ProEngine::new());
    pro.start(device.clone());

    let ctx = Arc::new(AppContext::new(device, music, fx, pro, port));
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
