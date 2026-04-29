// 调试模块
mod debug;
pub use debug::{log_debug, show_error};

// 提权决策模块
mod dup_check;
pub use dup_check::should_elevate;

// GUI 辅助模块
mod show_gui;
pub use show_gui::set_force_show;

use fltk::prelude::*;
use std::path::Path;

fn is_elevated() -> bool {
    #[cfg(unix)]
    unsafe { libc::getuid() == 0 }
    #[cfg(windows)]
    {
        #[link(name = "shell32")]
        extern "system" {
            fn IsUserAnAdmin() -> i32;
        }
        unsafe { IsUserAnAdmin() != 0 }
    }
}

pub fn run(title: &str) {
    std::panic::set_hook(Box::new(|info| {
        log_debug(&format!("PANIC occurred: {}", info));
    }));

    log_debug(&format!("=== {} starting ===", title));

    let app = fltk::app::App::default();
    let mut wind = fltk::window::Window::default().with_size(400, 200).with_label(title).center_screen();

    wind.set_color(fltk::enums::Color::White);

    let status = if is_elevated() { "Admin (Root)" } else { "User" };
    let display_text = format!("Current Privilege: {}", status);
    let mut frame = fltk::frame::Frame::new(50, 50, 300, 100, None);
    frame.set_label(&display_text);
    frame.set_label_size(18);

    wind.end();
    wind.show();

    log_debug(&format!("GUI window created and show() called. wind.shown()={}", wind.shown()));

    match app.run() {
        Ok(_) => log_debug("GUI event loop ended normally (Ok)"),
        Err(e) => log_debug(&format!("GUI event loop ended with ERROR: {}", e)),
    }
}

pub fn get_exe_path() -> String {
    if let Ok(appimage) = std::env::var("APPIMAGE") {
        return appimage;
    }
    if let Ok(exe) = std::env::current_exe() {
        return exe.to_string_lossy().into_owned();
    }
    let rpath = std::env::args().next().unwrap_or_else(|| "unknown".to_string());
    let path = Path::new(&rpath);
    if let Ok(abs) = std::fs::canonicalize(path) {
        return abs.to_string_lossy().into_owned();
    }
    path.to_string_lossy().into_owned()
}
