// Mở cửa sổ Desktop native bằng GTK3 + WebKit2GTK (qua dlopen động -> không gãy khi distro thiếu lib, tự fallback trình duyệt).

use std::ffi::{c_char, c_int, c_void, CString};
use std::process::Command;

const RTLD_LAZY: c_int = 1;
const RTLD_GLOBAL: c_int = 0x100;

extern "C" {
    fn dlopen(filename: *const c_char, flag: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

type FnGtkInitCheck = unsafe extern "C" fn(*mut c_int, *mut *mut *mut c_char) -> c_int;
type FnGtkWindowNew = unsafe extern "C" fn(c_int) -> *mut c_void;
type FnGtkWindowSetTitle = unsafe extern "C" fn(*mut c_void, *const c_char);
type FnGtkWindowSetDefaultSize = unsafe extern "C" fn(*mut c_void, c_int, c_int);
type FnGtkContainerAdd = unsafe extern "C" fn(*mut c_void, *mut c_void);
type FnGtkWidgetShowAll = unsafe extern "C" fn(*mut c_void);
type FnGtkMain = unsafe extern "C" fn();
type FnGtkMainQuit = unsafe extern "C" fn();
type FnGSignalConnectData = unsafe extern "C" fn(
    *mut c_void,
    *const c_char,
    *const c_void,
    *mut c_void,
    *const c_void,
    c_int,
) -> u64;

type FnWebkitNew = unsafe extern "C" fn() -> *mut c_void;
type FnWebkitLoadUri = unsafe extern "C" fn(*mut c_void, *const c_char);
type FnWebkitSetBg = unsafe extern "C" fn(*mut c_void, *const GdkRgba);

#[repr(C)]
struct GdkRgba {
    red: f64,
    green: f64,
    blue: f64,
    alpha: f64,
}

/// Khởi chạy cửa sổ Desktop native; trả về true nếu đã chạy xong GTK main loop.
pub fn open_native_window(url: &str, title: &str) -> bool {
    unsafe {
        let gtk = dlopen(b"libgtk-3.so.0\0".as_ptr() as *const c_char, RTLD_LAZY | RTLD_GLOBAL);
        if gtk.is_null() {
            return false;
        }
        // Thử webkit2gtk-4.1 trước (Arch/EndeavourOS/Ubuntu 24/Fedora), fallback 4.0 (Ubuntu 22)
        let mut wk = dlopen(b"libwebkit2gtk-4.1.so.0\0".as_ptr() as *const c_char, RTLD_LAZY | RTLD_GLOBAL);
        if wk.is_null() {
            wk = dlopen(b"libwebkit2gtk-4.0.so.37\0".as_ptr() as *const c_char, RTLD_LAZY | RTLD_GLOBAL);
        }
        if wk.is_null() {
            return false;
        }

        macro_rules! sym {
            ($lib:expr, $name:literal, $ty:ty) => {{
                let p = dlsym($lib, concat!($name, "\0").as_ptr() as *const c_char);
                if p.is_null() { return false; }
                std::mem::transmute::<*mut c_void, $ty>(p)
            }};
        }

        let gtk_init_check = sym!(gtk, "gtk_init_check", FnGtkInitCheck);
        let gtk_window_new = sym!(gtk, "gtk_window_new", FnGtkWindowNew);
        let gtk_window_set_title = sym!(gtk, "gtk_window_set_title", FnGtkWindowSetTitle);
        let gtk_window_set_default_size = sym!(gtk, "gtk_window_set_default_size", FnGtkWindowSetDefaultSize);
        let gtk_container_add = sym!(gtk, "gtk_container_add", FnGtkContainerAdd);
        let gtk_widget_show_all = sym!(gtk, "gtk_widget_show_all", FnGtkWidgetShowAll);
        let gtk_main = sym!(gtk, "gtk_main", FnGtkMain);
        let gtk_main_quit = sym!(gtk, "gtk_main_quit", FnGtkMainQuit);
        let g_signal_connect_data = sym!(gtk, "g_signal_connect_data", FnGSignalConnectData);
        let webkit_new = sym!(wk, "webkit_web_view_new", FnWebkitNew);
        let webkit_load_uri = sym!(wk, "webkit_web_view_load_uri", FnWebkitLoadUri);

        let mut argc: c_int = 0;
        let mut argv: *mut *mut c_char = std::ptr::null_mut();
        if gtk_init_check(&mut argc, &mut argv) == 0 {
            return false;
        }

        let win = gtk_window_new(0); // GTK_WINDOW_TOPLEVEL
        if win.is_null() {
            return false;
        }
        let c_title = CString::new(title).unwrap();
        let c_url = CString::new(url).unwrap();
        gtk_window_set_title(win, c_title.as_ptr());
        gtk_window_set_default_size(win, 1280, 820);

        let view = webkit_new();
        if view.is_null() {
            return false;
        }

        // Đặt màu nền tối #0F0F23 ngay từ đầu để không chớp trắng
        let set_bg_ptr = dlsym(wk, b"webkit_web_view_set_background_color\0".as_ptr() as *const c_char);
        if !set_bg_ptr.is_null() {
            let set_bg: FnWebkitSetBg = std::mem::transmute(set_bg_ptr);
            let dark = GdkRgba { red: 15.0 / 255.0, green: 15.0 / 255.0, blue: 35.0 / 255.0, alpha: 1.0 };
            set_bg(view, &dark);
        }

        gtk_container_add(win, view);
        g_signal_connect_data(
            win,
            b"destroy\0".as_ptr() as *const c_char,
            gtk_main_quit as *const c_void,
            std::ptr::null_mut(),
            std::ptr::null(),
            0,
        );

        webkit_load_uri(view, c_url.as_ptr());
        gtk_widget_show_all(win);
        gtk_main();
        true
    }
}

/// Fallback mở cửa sổ ứng dụng bằng trình duyệt hệ thống nếu không có WebKit2GTK
pub fn open_browser_fallback(url: &str) {
    let app_flag = format!("--app={}", url);
    for bin in ["chromium", "google-chrome", "brave", "vivaldi", "microsoft-edge"] {
        if Command::new(bin).arg(&app_flag).spawn().is_ok() {
            return;
        }
    }
    let _ = Command::new("xdg-open").arg(url).spawn();
}
