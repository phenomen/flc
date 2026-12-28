mod downloads;

use tauri::webview::{NewWindowResponse, WebviewWindowBuilder};
use tauri::{AppHandle, Manager};

#[tauri::command]
fn read_text_file(path: String) -> Result<String, String> {
    std::fs::read_to_string(&path).map_err(|e| format!("Failed to read file: {e}"))
}

#[tauri::command]
fn write_text_file(path: String, contents: String) -> Result<(), String> {
    std::fs::write(&path, contents).map_err(|e| format!("Failed to write file: {e}"))
}

/// CEF on Linux uses Chromium's X11 display scale (derived from the X resource `Xft.dpi`)
/// rather than the GTK scale Tauri sizes windows with. That mismatch shrinks CSS viewports on
/// scaled displays (e.g. 1280x800 physical becomes 988x618 CSS at 125 DPI), which is below
/// Foundry's 1024x768 minimum. Returns CEF's device scale factor, quantized to 1/64 like
/// Chromium does.
#[cfg(target_os = "linux")]
fn cef_device_scale_factor() -> f64 {
    use std::ffi::CStr;

    let xft_dpi = (|| -> Option<f64> {
        let xlib = x11_dl::xlib::Xlib::open().ok()?;
        unsafe {
            let display = (xlib.XOpenDisplay)(std::ptr::null());
            if display.is_null() {
                return None;
            }

            let resources = (xlib.XResourceManagerString)(display);
            let dpi = if resources.is_null() {
                None
            } else {
                CStr::from_ptr(resources).to_string_lossy().lines().find_map(|line| {
                    let (key, value) = line.split_once(':')?;
                    (key.trim() == "Xft.dpi").then(|| value.trim().parse::<f64>().ok()).flatten()
                })
            };

            (xlib.XCloseDisplay)(display);
            dpi
        }
    })()
    .unwrap_or(96.0);

    ((xft_dpi / 96.0 * 64.0).floor().max(64.0) / 64.0).max(1.0)
}

#[cfg(target_os = "linux")]
fn x11_cardinal_property(
    xlib: &x11_dl::xlib::Xlib,
    display: *mut x11_dl::xlib::Display,
    window: x11_dl::xlib::Window,
    name: &str,
) -> Option<Vec<i64>> {
    use std::ffi::CString;
    use std::os::raw::{c_int, c_long, c_uchar, c_ulong};

    let name = CString::new(name).ok()?;
    unsafe {
        let atom = (xlib.XInternAtom)(display, name.as_ptr(), 0);
        if atom == 0 {
            return None;
        }

        let mut actual_type: c_ulong = 0;
        let mut actual_format: c_int = 0;
        let mut nitems: c_ulong = 0;
        let mut bytes_after: c_ulong = 0;
        let mut data: *mut c_uchar = std::ptr::null_mut();
        let status = (xlib.XGetWindowProperty)(
            display,
            window,
            atom,
            0,
            256,
            0,
            x11_dl::xlib::XA_CARDINAL,
            &mut actual_type,
            &mut actual_format,
            &mut nitems,
            &mut bytes_after,
            &mut data,
        );

        if status != x11_dl::xlib::Success as c_int || data.is_null() {
            return None;
        }

        let values = if actual_type == x11_dl::xlib::XA_CARDINAL as c_ulong
            && actual_format == 32
            && bytes_after == 0
        {
            Some(std::slice::from_raw_parts(data.cast::<c_long>(), nitems as usize).to_vec())
        } else {
            None
        };

        (xlib.XFree)(data.cast());
        values
    }
}

/// Per-monitor working area from GTK's `_GTK_WORKAREAS_D*` root property. Unlike
/// `_NET_WORKAREA` (which Tauri's monitor API intersects with the monitor bounds), this property
/// correctly accounts for the GNOME top bar on each monitor.
#[cfg(target_os = "linux")]
fn gtk_work_area_for_monitor(monitor: &tauri::Monitor) -> Option<(i32, i32, u32, u32)> {
    let xlib = x11_dl::xlib::Xlib::open().ok()?;
    unsafe {
        let display = (xlib.XOpenDisplay)(std::ptr::null());
        if display.is_null() {
            return None;
        }

        let root = (xlib.XDefaultRootWindow)(display);
        let desktop = x11_cardinal_property(&xlib, display, root, "_NET_CURRENT_DESKTOP")
            .and_then(|values| values.first().copied())
            .and_then(|desktop| usize::try_from(desktop).ok())
            .unwrap_or(0);
        let values =
            x11_cardinal_property(&xlib, display, root, &format!("_GTK_WORKAREAS_D{desktop}"));
        (xlib.XCloseDisplay)(display);

        let values = values?;
        let monitor_position = *monitor.position();
        let monitor_size = *monitor.size();
        let monitor_left = monitor_position.x;
        let monitor_top = monitor_position.y;
        let monitor_right = monitor_left.saturating_add(monitor_size.width as i32);
        let monitor_bottom = monitor_top.saturating_add(monitor_size.height as i32);

        let mut best = None;
        let mut best_overlap = 0i64;
        for rect in values.chunks_exact(4) {
            let (x, y, width, height) =
                (rect[0] as i32, rect[1] as i32, rect[2] as u32, rect[3] as u32);
            let left = x.max(monitor_left);
            let top = y.max(monitor_top);
            let right = x.saturating_add(width as i32).min(monitor_right);
            let bottom = y.saturating_add(height as i32).min(monitor_bottom);
            if right > left && bottom > top {
                let overlap = (right - left) as i64 * (bottom - top) as i64;
                if overlap > best_overlap {
                    best_overlap = overlap;
                    best = Some((x, y, width, height));
                }
            }
        }
        best
    }
}

/// Initial size for a Foundry window, in Tauri's logical pixels. Uses the usual 1280x800 CSS
/// viewport when the monitor's work area can fit it, shrinking it otherwise, and accounts for
/// CEF's separate device scale factor on Linux.
#[cfg(target_os = "linux")]
fn initial_window_size(app: &AppHandle) -> (f64, f64) {
    const DEFAULT_WIDTH: f64 = 1280.0;
    const DEFAULT_HEIGHT: f64 = 800.0;
    // Room for the window manager's title bar, in physical pixels.
    const TITLEBAR_HEIGHT: f64 = 40.0;

    let scale = cef_device_scale_factor();
    let monitor = app.primary_monitor().ok().flatten();
    let runtime_scale = monitor
        .as_ref()
        .map(|monitor| monitor.scale_factor().max(1.0))
        .unwrap_or(1.0);

    let mut css_width = DEFAULT_WIDTH;
    let mut css_height = DEFAULT_HEIGHT;

    if let Some(monitor) = monitor {
        let (_, _, work_width, work_height) = gtk_work_area_for_monitor(&monitor)
            .unwrap_or_else(|| {
                let work_area = monitor.work_area();
                (
                    work_area.position.x,
                    work_area.position.y,
                    work_area.size.width,
                    work_area.size.height,
                )
            });
        if work_width > 0 && work_height > 0 {
            let available_width = work_width as f64 / scale;
            let available_height = (work_height as f64 - TITLEBAR_HEIGHT * runtime_scale)
                .max(1.0)
                / scale;
            css_width = css_width.min(available_width);
            css_height = css_height.min(available_height);
        }
    }

    (
        css_width * scale / runtime_scale,
        css_height * scale / runtime_scale,
    )
}

#[tauri::command]
async fn open_webview(
    app: AppHandle,
    source: tauri::Window,
    url: String,
    id: String,
    title: String,
    incognito: bool,
) -> Result<(), String> {
    // Sanitize ID to remove non-alphanumeric characters
    let sanitized_id: String = id.chars().filter(|c| c.is_alphanumeric()).collect();
    let mut new_id = format!("foundry{}", sanitized_id);

    // Check if a window with this label already exists
    if app.webview_windows().contains_key(&new_id) {
        let random_number = rand::random::<u32>() % 1000000;
        new_id = format!("foundry{}{}", sanitized_id, random_number);
    }

    // Open on the display the Join button was clicked from instead of always on the primary one.
    let target_monitor = source
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| app.primary_monitor().ok().flatten());
    let target_position = target_monitor.as_ref().map(|monitor| {
        let scale = monitor.scale_factor().max(1.0);
        let position = monitor.position();
        let size = monitor.size();
        (
            (position.x as f64 + size.width as f64 / 2.0) / scale,
            (position.y as f64 + size.height as f64 / 2.0) / scale,
        )
    });

    let builder = WebviewWindowBuilder::new(
        &app,
        &new_id,
        tauri::WebviewUrl::External(url.parse().map_err(|e| format!("Invalid URL: {}", e))?),
    )
    .title(format!("Foundry VTT - {}", title))
    .center()
    .closable(true)
    .devtools(true)
    .disable_drag_drop_handler()
    .focused(true)
    .general_autofill_enabled(false)
    .incognito(incognito)
    .maximizable(true)
    .minimizable(true)
    .resizable(true)
    .zoom_hotkeys_enabled(true)
    .on_new_window(|_url, _features| {
        // Allow popup windows to open
        NewWindowResponse::Allow
    });

    #[cfg(target_os = "linux")]
    let builder = {
        let (width, height) = initial_window_size(&app);
        builder.inner_size(width, height)
    };

    #[cfg(not(target_os = "linux"))]
    let builder = builder.inner_size(1280.0, 800.0);

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    let builder = builder.on_download(downloads::accept);

    // Supplying a position inside the source window's monitor makes `center()` pick that
    // monitor, since the runtime chooses the monitor containing the requested position.
    let builder = if let Some((x, y)) = target_position {
        builder.position(x, y)
    } else {
        builder
    };

    // CEF's native <select> popups are dismissed immediately on Linux X11, see
    // `linux-select-dropdown.js`.
    #[cfg(target_os = "linux")]
    let builder = builder.initialization_script(include_str!("linux-select-dropdown.js"));

    let _window = builder
        .build()
        .map_err(|e| format!("Failed to create webview: {}", e))?;

    #[cfg(target_os = "windows")]
    downloads::ask_where_to_save(&_window)
        .map_err(|e| format!("Failed to set up downloads: {}", e))?;

    Ok(())
}

/// Windows: the system WebView2, through wry.
#[cfg(target_os = "windows")]
fn webview_runtime() -> tauri_runtime_wry::Wry {
    tauri_runtime_wry::Wry::default()
}

/// macOS and Linux: Chromium, through CEF, shipped with the app.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn webview_runtime() -> tauri_runtime_cef::Cef {
    // The same switches Windows passes to WebView2 in `run`, so Foundry behaves alike everywhere.
    tauri_runtime_cef::Cef::default().command_line_args([
        ("force_high_performance_gpu", None::<&str>),
        ("allow-insecure-localhost", None),
        ("allow-running-insecure-content", None),
    ])
}

#[cfg(not(mobile))]
pub fn run() {
    #[cfg(target_os = "windows")]
    unsafe {
        std::env::set_var(
            "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
            "--force-high-performance-gpu --allow-insecure-localhost --allow-running-insecure-content --block-new-web-contents=false",
        );
    }

    // CEF always runs as an X11 window (XWayland under Wayland):
    // - Clear `EGL_PLATFORM` so an inherited `EGL_PLATFORM=wayland` doesn't clash with X11 EGL.
    // - Under Wayland, some desktops export `GDK_SCALE=2` regardless of the monitor (Omarchy's
    //   default), which renders XWayland apps at double size on a 1x display, so default to 1x
    //   there while leaving pure X11 HiDPI setups alone. `FLC_GDK_SCALE` overrides either.
    #[cfg(target_os = "linux")]
    unsafe {
        std::env::remove_var("EGL_PLATFORM");

        if let Ok(scale) = std::env::var("FLC_GDK_SCALE") {
            std::env::set_var("GDK_SCALE", scale);
        } else if std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty()) {
            std::env::set_var("GDK_SCALE", "1");
        }
    }

    tauri::Builder::default()
        .runtime(webview_runtime())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            open_webview,
            read_text_file,
            write_text_file
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
