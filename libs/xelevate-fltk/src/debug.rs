use std::io::Write;
use std::path::Path;

fn timestamp() -> String {
    let d = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    format!("{}", d.as_secs())
}

pub fn log_debug(msg: &str) {
    let exe_path = super::get_exe_path();
    let log_path = Path::new(&exe_path)
        .parent()
        .map(|p| p.join("debug.log"))
        .unwrap_or_else(|| Path::new("/tmp/xelevate_debug.log").to_path_buf());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&log_path) {
        let _ = writeln!(f, "[{}] {}", timestamp(), msg);
    }
}

use fltk::{
    app::App,
    prelude::*,
    text::{TextBuffer, TextDisplay},
    window::Window,
};

pub fn show_error(title: &str, msg: &str) {
    let app = App::default();

    let mut wind = Window::default().with_size(400, 200).with_label(title).center_screen();

    wind.set_color(fltk::enums::Color::from_rgb(240, 240, 240));

    let mut display = TextDisplay::new(10, 10, 380, 180, "");
    display.set_frame(fltk::enums::FrameType::FlatBox);
    display.set_color(fltk::enums::Color::from_rgb(240, 240, 240));

    let mut buf = TextBuffer::default();
    buf.set_text(msg);
    display.set_buffer(buf);

    wind.end();
    wind.show();

    // 运行错误弹窗的事件循环
    app.run().unwrap_or_default();
}
