// HTTP + SSE Server phục vụ giao diện Pro-Max cho Desktop Linux (WebKit2GTK) và Mobile PWA/APK Bridge qua LAN.

use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::ambilight::ProEngine;
use crate::audio::MusicEngine;
use crate::fx_engine::{static_heartbeat_frame, FxEngine};
use crate::hid::M75Device;
use crate::json_mini::{self, Json};
use crate::keymap_data::M75_KEYS;
use crate::protocol::{boost_rgb, KeyAction, LightConfig, MacroStep, SystemConfig};

// Nhúng trọn bộ tài sản UI vào binary để AppImage là 1 tệp thực thi hoàn toàn độc lập
const INDEX_HTML: &str = include_str!("../web/index.html");
const STYLE_CSS: &str = include_str!("../web/style.css");
const APP_JS: &str = include_str!("../web/app.js");
const MANIFEST_JSON: &str = include_str!("../web/manifest.json");
const ICON_SVG: &str = include_str!("../web/icon.svg");

pub struct AppContext {
    pub device: Arc<Mutex<M75Device>>,
    pub music: Arc<MusicEngine>,
    pub fx: Arc<FxEngine>,
    pub pro: Arc<ProEngine>,
    pub port: u16,
    pub state_path: PathBuf,
    pub saved_state: Mutex<String>,
    pub side_light_mode: Mutex<u8>,
}

impl AppContext {
    pub fn new(device: Arc<Mutex<M75Device>>, music: Arc<MusicEngine>, fx: Arc<FxEngine>, pro: Arc<ProEngine>, port: u16) -> Self {
        let dir = config_dir();
        let _ = fs::create_dir_all(&dir);
        let state_path = dir.join("state.json");
        let saved = fs::read_to_string(&state_path).unwrap_or_else(|_| "{}".into());
        Self {
            device,
            music,
            fx,
            pro,
            port,
            state_path,
            saved_state: Mutex::new(saved),
            side_light_mode: Mutex::new(0x20),
        }
    }
}

fn config_dir() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("m75-studio");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".config").join("m75-studio");
    }
    PathBuf::from("/tmp/m75-studio")
}

pub fn get_lan_ip() -> String {
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = sock.local_addr() {
                return addr.ip().to_string();
            }
        }
    }
    "127.0.0.1".into()
}

pub fn start_server(ctx: Arc<AppContext>, bind_addr: &str) -> Result<(), String> {
    let listener = TcpListener::bind(bind_addr).map_err(|e| format!("Không bind được {}: {}", bind_addr, e))?;
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let c = ctx.clone();
            thread::spawn(move || handle_client(stream, c));
        }
    });
    Ok(())
}

fn handle_client(mut stream: TcpStream, ctx: Arc<AppContext>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut reader = BufReader::new(match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    });

    let mut req_line = String::new();
    if reader.read_line(&mut req_line).unwrap_or(0) == 0 {
        return;
    }
    let parts: Vec<&str> = req_line.split_whitespace().collect();
    if parts.len() < 2 {
        return;
    }
    let method = parts[0];
    let path = parts[1].split('?').next().unwrap_or("/");

    let mut content_len: usize = 0;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_len = v.trim().parse().unwrap_or(0);
            }
        }
    }

    if method == "OPTIONS" {
        write_resp(&mut stream, "204 No Content", "text/plain", b"");
        return;
    }

    let mut body = vec![0u8; content_len.min(2 * 1024 * 1024)];
    if !body.is_empty() && reader.read_exact(&mut body).is_err() {
        return;
    }
    let body_str = String::from_utf8_lossy(&body);

    match (method, path) {
        ("GET", "/") | ("GET", "/index.html") => write_resp(&mut stream, "200 OK", "text/html; charset=utf-8", INDEX_HTML.as_bytes()),
        ("GET", "/style.css") => write_resp(&mut stream, "200 OK", "text/css; charset=utf-8", STYLE_CSS.as_bytes()),
        ("GET", "/app.js") => write_resp(&mut stream, "200 OK", "application/javascript; charset=utf-8", APP_JS.as_bytes()),
        ("GET", "/manifest.json") => write_resp(&mut stream, "200 OK", "application/manifest+json; charset=utf-8", MANIFEST_JSON.as_bytes()),
        ("GET", "/icon.svg") => write_resp(&mut stream, "200 OK", "image/svg+xml", ICON_SVG.as_bytes()),
        ("GET", "/api/layout") => {
            let arr: Vec<Json> = M75_KEYS.iter().map(|k| {
                let mut m = BTreeMap::new();
                m.insert("code".into(), Json::Num(k.code as f64));
                m.insert("name".into(), Json::Str(k.name.into()));
                m.insert("key_index".into(), Json::Num(k.key_index as f64));
                m.insert("light_index".into(), Json::Num(k.light_index as f64));
                m.insert("row".into(), Json::Num(k.row as f64));
                m.insert("col".into(), Json::Num(k.col as f64));
                m.insert("x".into(), Json::Num(k.x as f64));
                m.insert("y".into(), Json::Num(k.y as f64));
                m.insert("w".into(), Json::Num(k.w as f64));
                m.insert("h".into(), Json::Num(k.h as f64));
                Json::Obj(m)
            }).collect();
            write_json(&mut stream, "200 OK", &Json::Arr(arr));
        }
        ("GET", "/api/status") => {
            let status_json = build_status_json(&ctx);
            write_json(&mut stream, "200 OK", &status_json);
        }
        ("GET", "/api/state") => {
            let s = ctx.saved_state.lock().unwrap().clone();
            write_resp(&mut stream, "200 OK", "application/json; charset=utf-8", s.as_bytes());
        }
        ("POST", "/api/state/save") => {
            if json_mini::parse(&body_str).is_ok() {
                let _ = fs::write(&ctx.state_path, body_str.as_bytes());
                *ctx.saved_state.lock().unwrap() = body_str.into_owned();
                write_ok(&mut stream, "Đã lưu cấu hình");
            } else {
                write_err(&mut stream, "JSON không hợp lệ");
            }
        }
        ("POST", "/api/detect") => {
            if let Ok(mut d) = ctx.device.lock() {
                d.detect_and_open();
            }
            let status_json = build_status_json(&ctx);
            write_json(&mut stream, "200 OK", &status_json);
        }
        ("POST", "/api/light") => handle_light(&mut stream, &ctx, &body_str),
        ("POST", "/api/side-light") => handle_side_light(&mut stream, &ctx, &body_str),
        ("POST", "/api/fx") => handle_fx(&mut stream, &ctx, &body_str),
        ("POST", "/api/user-light") => handle_user_light(&mut stream, &ctx, &body_str),
        ("POST", "/api/music") => handle_music(&mut stream, &ctx, &body_str),
        ("POST", "/api/keymap/single") => handle_keymap_single(&mut stream, &ctx, &body_str),
        ("POST", "/api/keymap/full") => handle_keymap_full(&mut stream, &ctx, &body_str),
        ("POST", "/api/macros") => handle_macros(&mut stream, &ctx, &body_str),
        ("POST", "/api/system") => handle_system(&mut stream, &ctx, &body_str),
        ("POST", "/api/pro") => handle_pro(&mut stream, &ctx, &body_str),
        ("POST", "/api/reset") => {
            ctx.music.config.lock().unwrap().enabled = false;
            ctx.fx.config.lock().unwrap().enabled = false;
            ctx.pro.config.lock().unwrap().ambilight_enabled = false;
            let res = ctx.device.lock().unwrap().factory_reset();
            match res {
                Ok(()) => write_ok(&mut stream, "Đã khôi phục cài đặt gốc bàn phím M75"),
                Err(e) => write_err(&mut stream, &e),
            }
        }
        ("GET", "/api/events") => handle_sse(stream, ctx),
        _ => write_resp(&mut stream, "404 Not Found", "text/plain", b"Not Found"),
    }
}

fn build_status_json(ctx: &AppContext) -> Json {
    let st = ctx.device.lock().unwrap().status.clone();
    let mc = ctx.music.config.lock().unwrap().clone();
    let fc = ctx.fx.config.lock().unwrap().clone();
    let pc = ctx.pro.config.lock().unwrap().clone();
    let pt = ctx.pro.telemetry.lock().unwrap().clone();
    let side_mode = *ctx.side_light_mode.lock().unwrap();
    let lan_ip = get_lan_ip();

    let mut m = BTreeMap::new();
    m.insert("mode".into(), Json::Str(st.mode.as_str().into()));
    m.insert("path".into(), Json::Str(st.path));
    m.insert("name".into(), Json::Str(if st.name.is_empty() { "XINMENG M75".into() } else { st.name }));
    m.insert("battery".into(), match st.battery {
        Some(b) => Json::Num(b as f64),
        None => Json::Null,
    });
    m.insert("permission_denied".into(), Json::Bool(st.permission_denied));
    m.insert("bt_hint".into(), Json::Bool(st.bt_hint));
    m.insert("last_error".into(), Json::Str(st.last_error));
    m.insert("music_enabled".into(), Json::Bool(mc.enabled));
    m.insert("fx_enabled".into(), Json::Bool(fc.enabled));
    m.insert("fx_effect".into(), Json::Str(fc.effect));
    m.insert("side_light_mode".into(), Json::Num(side_mode as f64));
    m.insert("ambilight_enabled".into(), Json::Bool(pc.ambilight_enabled));
    m.insert("wpm_glow_enabled".into(), Json::Bool(pc.wpm_glow_enabled));
    m.insert("auto_profile_enabled".into(), Json::Bool(pc.auto_profile_enabled));
    m.insert("battery_guard_enabled".into(), Json::Bool(pc.battery_guard_enabled));
    m.insert("battery_guard_triggered".into(), Json::Bool(pt.battery_guard_triggered));
    m.insert("active_window".into(), Json::Str(pt.active_window));
    m.insert("lan_url".into(), Json::Str(format!("http://{}:{}", lan_ip, ctx.port)));
    m.insert("version".into(), Json::Str("1.1.0".into()));
    Json::Obj(m)
}

fn handle_light(stream: &mut TcpStream, ctx: &AppContext, body: &str) {
    let j = match json_mini::parse(body) {
        Ok(v) => v,
        Err(e) => return write_err(stream, &e),
    };
    // Tắt nhạc / Live FX / ambilight khi chuyển sang chế độ đèn tích hợp
    ctx.music.config.lock().unwrap().enabled = false;
    ctx.fx.config.lock().unwrap().enabled = false;
    ctx.pro.config.lock().unwrap().ambilight_enabled = false;

    let boost = j.get("boost").and_then(Json::as_bool).unwrap_or(false);
    let raw_r = j.get("r").and_then(Json::as_u8).unwrap_or(124);
    let raw_g = j.get("g").and_then(Json::as_u8).unwrap_or(58);
    let raw_b = j.get("b").and_then(Json::as_u8).unwrap_or(237);
    let (r, g, b) = boost_rgb(raw_r, raw_g, raw_b, boost);

    let cfg = LightConfig {
        mode: j.get("mode").and_then(Json::as_u8).unwrap_or(11),
        r,
        g,
        b,
        colorful: j.get("colorful").and_then(Json::as_bool).unwrap_or(false),
        brightness: j.get("brightness").and_then(Json::as_u8).unwrap_or(5),
        speed: j.get("speed").and_then(Json::as_u8).unwrap_or(3),
        direction: j.get("direction").and_then(Json::as_u8).unwrap_or(0),
    };
    match ctx.device.lock().unwrap().apply_light(cfg) {
        Ok(()) => write_ok(stream, "Đã áp dụng hiệu ứng LED"),
        Err(e) => write_err(stream, &e),
    }
}

fn handle_side_light(stream: &mut TcpStream, ctx: &AppContext, body: &str) {
    let j = match json_mini::parse(body) {
        Ok(v) => v,
        Err(e) => return write_err(stream, &e),
    };
    let mode = j.get("mode").and_then(Json::as_u8).unwrap_or(0x20).clamp(0x20, 0x29);
    *ctx.side_light_mode.lock().unwrap() = mode;
    match ctx.device.lock().unwrap().apply_side_light(mode) {
        Ok(()) => write_ok(stream, "Đã cập nhật LED viền 2 bên"),
        Err(e) => write_err(stream, &e),
    }
}

fn handle_fx(stream: &mut TcpStream, ctx: &AppContext, body: &str) {
    let j = match json_mini::parse(body) {
        Ok(v) => v,
        Err(e) => return write_err(stream, &e),
    };
    let save_static = j.get("save_static").and_then(Json::as_bool).unwrap_or(false);
    let mut fc = ctx.fx.config.lock().unwrap().clone();
    if let Some(v) = j.get("enabled").and_then(Json::as_bool) { fc.enabled = v; }
    if let Some(v) = j.get("effect").and_then(Json::as_str) { fc.effect = v.into(); }
    if let Some(v) = j.get("speed").and_then(Json::as_u8) { fc.speed = v.clamp(1, 5); }
    if let Some(v) = j.get("brightness").and_then(Json::as_u8) { fc.brightness = v.clamp(1, 5); }
    if let Some(v) = j.get("boost").and_then(Json::as_bool) { fc.boost = v; }
    if let Some(arr) = j.get("primary").and_then(Json::as_arr) {
        if arr.len() == 3 {
            fc.primary = [
                arr[0].as_u8().unwrap_or(230),
                arr[1].as_u8().unwrap_or(0),
                arr[2].as_u8().unwrap_or(255),
            ];
        }
    }
    if let Some(arr) = j.get("secondary").and_then(Json::as_arr) {
        if arr.len() == 3 {
            fc.secondary = [
                arr[0].as_u8().unwrap_or(255),
                arr[1].as_u8().unwrap_or(0),
                arr[2].as_u8().unwrap_or(20),
            ];
        }
    }

    if save_static {
        ctx.music.config.lock().unwrap().enabled = false;
        ctx.pro.config.lock().unwrap().ambilight_enabled = false;
        fc.enabled = false;
        *ctx.fx.config.lock().unwrap() = fc.clone();
        let keys = static_heartbeat_frame(fc.primary, fc.secondary, fc.boost);
        return match ctx.device.lock().unwrap().apply_user_light(fc.brightness, &keys) {
            Ok(()) => write_ok(stream, "Đã lưu cứng hình Nhịp tim Tím-Đỏ lên bộ nhớ M75"),
            Err(e) => write_err(stream, &e),
        };
    }

    if fc.enabled {
        ctx.music.config.lock().unwrap().enabled = false;
        ctx.pro.config.lock().unwrap().ambilight_enabled = false;
    }
    *ctx.fx.config.lock().unwrap() = fc.clone();
    write_ok(stream, if fc.enabled { "Đã bật Live Studio FX" } else { "Đã tắt Live Studio FX" });
}

fn handle_user_light(stream: &mut TcpStream, ctx: &AppContext, body: &str) {
    let j = match json_mini::parse(body) {
        Ok(v) => v,
        Err(e) => return write_err(stream, &e),
    };
    ctx.music.config.lock().unwrap().enabled = false;
    ctx.fx.config.lock().unwrap().enabled = false;
    ctx.pro.config.lock().unwrap().ambilight_enabled = false;

    let brightness = j.get("brightness").and_then(Json::as_u8).unwrap_or(5);
    let boost = j.get("boost").and_then(Json::as_bool).unwrap_or(false);
    let mut colors = Vec::new();
    if let Some(arr) = j.get("keys").and_then(Json::as_arr) {
        for item in arr {
            if let (Some(idx), Some(r), Some(g), Some(b)) = (
                item.get("idx").and_then(Json::as_u8),
                item.get("r").and_then(Json::as_u8),
                item.get("g").and_then(Json::as_u8),
                item.get("b").and_then(Json::as_u8),
            ) {
                let (br, bg, bb) = boost_rgb(r, g, b, boost);
                colors.push((idx, br, bg, bb));
            }
        }
    }
    match ctx.device.lock().unwrap().apply_user_light(brightness, &colors) {
        Ok(()) => write_ok(stream, "Đã nạp màu Per-Key RGB lên bàn phím"),
        Err(e) => write_err(stream, &e),
    }
}

fn handle_music(stream: &mut TcpStream, ctx: &AppContext, body: &str) {
    let j = match json_mini::parse(body) {
        Ok(v) => v,
        Err(e) => return write_err(stream, &e),
    };
    let mut mc = ctx.music.config.lock().unwrap();
    if let Some(en) = j.get("enabled").and_then(Json::as_bool) {
        mc.enabled = en;
        if en {
            ctx.fx.config.lock().unwrap().enabled = false;
            ctx.pro.config.lock().unwrap().ambilight_enabled = false;
        }
    }
    if let Some(v) = j.get("foremode").and_then(Json::as_u8) { mc.foremode = v; }
    if let Some(v) = j.get("backmode").and_then(Json::as_u8) { mc.backmode = v; }
    if let Some(v) = j.get("back_brightness").and_then(Json::as_u8) { mc.back_brightness = v; }
    if let Some(v) = j.get("amplitude").and_then(Json::as_f64) { mc.amplitude = (v as f32).clamp(0.3, 4.0); }
    if let Some(v) = j.get("agc").and_then(Json::as_bool) { mc.agc = v; }
    if let Some(v) = j.get("source").and_then(Json::as_str) { mc.source = v.into(); }
    write_ok(stream, if mc.enabled { "Đã bật Nhảy theo nhạc" } else { "Đã tắt Nhảy theo nhạc" });
}

fn parse_action(j: &Json) -> KeyAction {
    let kind = j.get("kind").and_then(Json::as_str).unwrap_or("default");
    match kind {
        "disable" => KeyAction::Disable,
        "key" => KeyAction::Key {
            modifiers: j.get("modifiers").and_then(Json::as_u8).unwrap_or(0),
            hid_code: j.get("hid_code").and_then(Json::as_u8).unwrap_or(0),
        },
        "mouse" => KeyAction::Mouse {
            sub: j.get("sub").and_then(Json::as_u8).unwrap_or(1),
            val: j.get("val").and_then(Json::as_u8).unwrap_or(1),
        },
        "media" => KeyAction::Media {
            usage_lo: j.get("usage_lo").and_then(Json::as_u8).unwrap_or(0xCD),
            usage_hi: j.get("usage_hi").and_then(Json::as_u8).unwrap_or(0x00),
        },
        "macro" => KeyAction::Macro {
            index: j.get("macro_index").and_then(Json::as_u8).unwrap_or(0),
            mode: j.get("play_mode").and_then(Json::as_u8).unwrap_or(0),
            repeats: j.get("repeats").and_then(Json::as_u8).unwrap_or(1),
        },
        _ => KeyAction::Default(j.get("default_code").and_then(Json::as_u8).unwrap_or(0)),
    }
}

fn handle_keymap_single(stream: &mut TcpStream, ctx: &AppContext, body: &str) {
    let j = match json_mini::parse(body) {
        Ok(v) => v,
        Err(e) => return write_err(stream, &e),
    };
    let fn_layer = j.get("fn_layer").and_then(Json::as_bool).unwrap_or(false);
    let key_index = j.get("key_index").and_then(Json::as_u8).unwrap_or(0);
    let action = parse_action(&j);
    let mut all = Vec::new();
    if let Some(arr) = j.get("all_overrides").and_then(Json::as_arr) {
        for item in arr {
            if let Some(idx) = item.get("key_index").and_then(Json::as_u8) {
                all.push((idx, parse_action(item)));
            }
        }
    } else {
        all.push((key_index, action.clone()));
    }
    match ctx.device.lock().unwrap().apply_single_key(fn_layer, key_index, &action, &all) {
        Ok(()) => write_ok(stream, "Đã cập nhật phím"),
        Err(e) => write_err(stream, &e),
    }
}

fn handle_keymap_full(stream: &mut TcpStream, ctx: &AppContext, body: &str) {
    let j = match json_mini::parse(body) {
        Ok(v) => v,
        Err(e) => return write_err(stream, &e),
    };
    let fn_layer = j.get("fn_layer").and_then(Json::as_bool).unwrap_or(false);
    let mut overrides = Vec::new();
    if let Some(arr) = j.get("overrides").and_then(Json::as_arr) {
        for item in arr {
            if let Some(idx) = item.get("key_index").and_then(Json::as_u8) {
                overrides.push((idx, parse_action(item)));
            }
        }
    }
    match ctx.device.lock().unwrap().apply_full_keymap(fn_layer, &overrides) {
        Ok(()) => write_ok(stream, "Đã nạp toàn bộ layer phím"),
        Err(e) => write_err(stream, &e),
    }
}

fn handle_macros(stream: &mut TcpStream, ctx: &AppContext, body: &str) {
    let j = match json_mini::parse(body) {
        Ok(v) => v,
        Err(e) => return write_err(stream, &e),
    };
    let mut macros = Vec::new();
    if let Some(arr) = j.get("macros").and_then(Json::as_arr) {
        for m in arr {
            let mut steps = Vec::new();
            if let Some(sarr) = m.get("steps").and_then(Json::as_arr) {
                for st in sarr {
                    steps.push(MacroStep {
                        kind: st.get("kind").and_then(Json::as_u8).unwrap_or(0),
                        code: st.get("code").and_then(Json::as_u8).unwrap_or(0),
                        delay_ms: st.get("delay_ms").and_then(Json::as_u64).unwrap_or(20).min(65535) as u16,
                    });
                }
            }
            macros.push(steps);
        }
    }
    match ctx.device.lock().unwrap().apply_macros(&macros) {
        Ok(()) => write_ok(stream, "Đã nạp Macro vào bộ nhớ bàn phím"),
        Err(e) => write_err(stream, &e),
    }
}

fn handle_system(stream: &mut TcpStream, ctx: &AppContext, body: &str) {
    let j = match json_mini::parse(body) {
        Ok(v) => v,
        Err(e) => return write_err(stream, &e),
    };
    let cfg = SystemConfig {
        disable_win: j.get("disable_win").and_then(Json::as_bool).unwrap_or(false),
        disable_alt_f4: j.get("disable_alt_f4").and_then(Json::as_bool).unwrap_or(false),
        disable_alt_tab: j.get("disable_alt_tab").and_then(Json::as_bool).unwrap_or(false),
        fn_toggle: j.get("fn_toggle").and_then(Json::as_bool).unwrap_or(false),
        sleep_time: j.get("sleep_time").and_then(Json::as_u8).unwrap_or(2),
        debounce_level: j.get("debounce_level").and_then(Json::as_u8).unwrap_or(1),
    };
    match ctx.device.lock().unwrap().apply_system(cfg) {
        Ok(()) => write_ok(stream, "Đã lưu cài đặt hệ thống lên M75"),
        Err(e) => write_err(stream, &e),
    }
}

fn handle_pro(stream: &mut TcpStream, ctx: &AppContext, body: &str) {
    let j = match json_mini::parse(body) {
        Ok(v) => v,
        Err(e) => return write_err(stream, &e),
    };
    let mut pc = ctx.pro.config.lock().unwrap();
    if let Some(v) = j.get("ambilight_enabled").and_then(Json::as_bool) {
        pc.ambilight_enabled = v;
        if v {
            ctx.music.config.lock().unwrap().enabled = false;
            ctx.fx.config.lock().unwrap().enabled = false;
        }
    }
    if let Some(v) = j.get("ambilight_saturation").and_then(Json::as_f64) { pc.ambilight_saturation = (v as f32).clamp(0.5, 2.5); }
    if let Some(v) = j.get("ambilight_brightness").and_then(Json::as_u8) { pc.ambilight_brightness = v.min(5); }
    if let Some(v) = j.get("wpm_glow_enabled").and_then(Json::as_bool) { pc.wpm_glow_enabled = v; }
    if let Some(v) = j.get("current_wpm").and_then(Json::as_u64) { pc.current_wpm = v.min(400) as u16; }
    if let Some(v) = j.get("battery_guard_enabled").and_then(Json::as_bool) { pc.battery_guard_enabled = v; }
    if let Some(v) = j.get("battery_guard_threshold").and_then(Json::as_u8) { pc.battery_guard_threshold = v.clamp(5, 60); }
    if let Some(v) = j.get("auto_profile_enabled").and_then(Json::as_bool) { pc.auto_profile_enabled = v; }
    if let Some(arr) = j.get("app_rules").and_then(Json::as_arr) {
        let mut rules = Vec::new();
        for r in arr {
            if let (Some(pat), Some(preset)) = (r.get("pattern").and_then(Json::as_str), r.get("preset").and_then(Json::as_str)) {
                rules.push((pat.into(), preset.into()));
            }
        }
        pc.app_rules = rules;
    }
    write_ok(stream, "Đã cập nhật tính năng Pro Studio");
}

fn handle_sse(mut stream: TcpStream, ctx: Arc<AppContext>) {
    let hdr = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nAccess-Control-Allow-Origin: *\r\nConnection: keep-alive\r\n\r\n";
    if stream.write_all(hdr.as_bytes()).is_err() {
        return;
    }
    let mut tick = 0u64;
    loop {
        let mt = ctx.music.telemetry.lock().unwrap().clone();
        let pt = ctx.pro.telemetry.lock().unwrap().clone();
        let fc = ctx.fx.config.lock().unwrap().clone();
        let ft = ctx.fx.telemetry.lock().unwrap().clone();
        let st = ctx.device.lock().unwrap().status.clone();

        let mut m = BTreeMap::new();
        m.insert("mode".into(), Json::Str(st.mode.as_str().into()));
        m.insert("battery".into(), match st.battery { Some(b) => Json::Num(b as f64), None => Json::Null });
        m.insert("permission_denied".into(), Json::Bool(st.permission_denied));
        m.insert("bands".into(), Json::Arr(mt.bands.iter().map(|&v| Json::Num(v as f64)).collect()));
        m.insert("peak".into(), Json::Num(mt.peak as f64));
        m.insert("beat".into(), Json::Bool(mt.beat));
        m.insert("audio_backend".into(), Json::Str(mt.backend));
        m.insert("ambilight_avg".into(), Json::Arr(pt.ambilight_avg.iter().map(|&v| Json::Num(v as f64)).collect()));
        m.insert("active_window".into(), Json::Str(pt.active_window));
        m.insert("matched_rule".into(), Json::Str(pt.matched_rule));
        m.insert("battery_guard_triggered".into(), Json::Bool(pt.battery_guard_triggered));
        m.insert("fx_enabled".into(), Json::Bool(fc.enabled));
        m.insert("fx_effect".into(), Json::Str(fc.effect.clone()));
        if fc.enabled && !ft.keys.is_empty() {
            m.insert("fx_keys".into(), Json::Arr(ft.keys.iter().map(|&(i, r, g, b)| {
                Json::Arr(vec![Json::Num(i as f64), Json::Num(r as f64), Json::Num(g as f64), Json::Num(b as f64)])
            }).collect()));
        }

        let payload = format!("data: {}\n\n", Json::Obj(m).to_string_compact());
        if stream.write_all(payload.as_bytes()).is_err() {
            break;
        }
        tick += 1;
        // Nhịp nhanh khi nhạc, Live FX hoặc ambilight đang chạy; 1 FPS khi rảnh để tiết kiệm CPU
        let fast = ctx.music.config.lock().unwrap().enabled || fc.enabled || ctx.pro.config.lock().unwrap().ambilight_enabled;
        thread::sleep(Duration::from_millis(if fast { 65 } else if tick % 2 == 0 { 600 } else { 400 }));
    }
}

fn write_ok(stream: &mut TcpStream, msg: &str) {
    let mut m = BTreeMap::new();
    m.insert("ok".into(), Json::Bool(true));
    m.insert("message".into(), Json::Str(msg.into()));
    write_json(stream, "200 OK", &Json::Obj(m));
}

fn write_err(stream: &mut TcpStream, msg: &str) {
    let mut m = BTreeMap::new();
    m.insert("ok".into(), Json::Bool(false));
    m.insert("error".into(), Json::Str(msg.into()));
    write_json(stream, "400 Bad Request", &Json::Obj(m));
}

fn write_json(stream: &mut TcpStream, status: &str, j: &Json) {
    let s = j.to_string_compact();
    write_resp(stream, status, "application/json; charset=utf-8", s.as_bytes());
}

fn write_resp(stream: &mut TcpStream, status: &str, ctype: &str, body: &[u8]) {
    let hdr = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
        status, ctype, body.len()
    );
    let _ = stream.write_all(hdr.as_bytes());
    let _ = stream.write_all(body);
}
