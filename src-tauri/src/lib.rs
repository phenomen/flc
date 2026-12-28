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

/// Initial size for a Foundry window, in Tauri's logical pixels. Uses the usual 1280x800 CSS
/// viewport when the monitor's work area can fit it, shrinking it otherwise, and accounts for
/// CEF's separate device scale factor on Linux.
#[cfg(target_os = "linux")]
fn initial_window_size(app: &AppHandle) -> (f64, f64) {
    const DEFAULT_WIDTH: f64 = 1280.0;
    const DEFAULT_HEIGHT: f64 = 800.0;
    // Rough room for the window manager's title bar, in physical pixels.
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
        let work_area = monitor.work_area().size;
        if work_area.width > 0 && work_area.height > 0 {
            let available_width = work_area.width as f64 / scale;
            let available_height = (work_area.height as f64 - TITLEBAR_HEIGHT * runtime_scale)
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
