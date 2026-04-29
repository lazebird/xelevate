#![windows_subsystem = "windows"]

const TITLE: &str = "fltk-ec - elevated-command crate";

use xelevate_fltk::show_error;

fn main() {
    let start = std::time::Instant::now();
    xelevate_fltk::log_debug(&format!("--- fltk-ec starting at {:?} ---", start.elapsed()));

    if !xelevate_fltk::should_elevate() || elevated_command::Command::is_elevated() {
        xelevate_fltk::log_debug("Elevation not needed or already elevated, showing GUI");
        xelevate_fltk::set_force_show(0.5);
        xelevate_fltk::run(TITLE);
        return;
    }

    let exe = xelevate_fltk::get_exe_path();
    xelevate_fltk::log_debug(&format!("Calling elevated-command crate for exe={}", exe));

    let std_cmd = std::process::Command::new(exe);
    let cmd = elevated_command::Command::new(std_cmd);

    #[cfg(target_os = "linux")]
    {
        use std::{thread::sleep, time::Duration};
        sleep(Duration::from_millis(300)); // wait for polkit agent to be ready
    }

    // elevated-command 跨平台返回值不同：
    // - Windows: ShellExecuteW 返回 HINSTANCE，>32 表示成功启动
    // - Linux:   pkexec 返回正常退出码，0 表示成功
    let mut result: Result<(), String> = Err("init".to_string());
    for i in 0..5 {
        match cmd.output() {
            Ok(out) => {
                let code = out.status.code().unwrap_or(-1);
                let succeeded = if cfg!(windows) { code > 32 } else { code == 0 };
                if succeeded {
                    xelevate_fltk::log_debug(&format!("elevated-command succeeded (code {})", code));
                    return;
                }
                xelevate_fltk::log_debug(&format!("elevated-command attempt {} failed with code: {}", i + 1, code));
                if code == 126 {
                    return; // user canceled (Linux pkexec)
                }
                result = Err(format!("Code {}", code));
            }
            Err(e) => {
                xelevate_fltk::log_debug(&format!("elevated-command attempt {} failed: {}", i + 1, e));
                result = Err(e.to_string());
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }

    let err_msg = format!("elevated-command failed after 5 attempts: {}", result.unwrap_err());
    xelevate_fltk::log_debug(&err_msg);
    show_error("Elevation Error", &err_msg);
}
