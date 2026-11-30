// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// CEF (macOS and Linux) re-launches this executable as its renderer, GPU and utility
// processes. The attribute runs those helper processes and returns before anything
// else in `main`, so it must stay the first thing `main` does.
#[cfg_attr(
    any(target_os = "macos", target_os = "linux"),
    tauri_runtime_cef::cef_entry_point
)]
fn main() {
    flc_lib::run()
}

#[unsafe(no_mangle)]
#[cfg(target_os = "windows")]
pub static NvOptimusEnablement: u32 = 0x00000001;

#[unsafe(no_mangle)]
#[cfg(target_os = "windows")]
pub static AmdPowerXpressRequestHighPerformance: i32 = 1;
