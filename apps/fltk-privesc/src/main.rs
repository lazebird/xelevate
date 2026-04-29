#![windows_subsystem = "windows"]

const TITLE: &str = "fltk-privesc - privesc crate";

use xelevate_fltk::show_error;
#[cfg(target_os = "linux")]
mod env_linux;

fn is_elevated() -> bool {
    #[cfg(unix)]
    unsafe {
        libc::getuid() == 0
    }
    #[cfg(windows)]
    {
        #[link(name = "shell32")]
        extern "system" {
            fn IsUserAnAdmin() -> i32;
        }
        unsafe { IsUserAnAdmin() != 0 }
    }
}
fn main() {
    #[cfg(target_os = "linux")]
    env_linux::load_env_from_file();

    let start = std::time::Instant::now();
    xelevate_fltk::log_debug(&format!("--- fltk-privesc starting at {:?} ---", start.elapsed()));

    if is_elevated() || !xelevate_fltk::should_elevate() {
        xelevate_fltk::log_debug("No need to elevate, showing GUI");
        xelevate_fltk::set_force_show(0.5);
        xelevate_fltk::run(TITLE);
        return;
    }

    #[cfg(target_os = "linux")]
    {
        use std::{thread::sleep, time::Duration};
        sleep(Duration::from_millis(300)); // wait for polkit agent to be ready
    }

    let exe = xelevate_fltk::get_exe_path();
    xelevate_fltk::log_debug(&format!("Calling privesc crate for exe={}", exe));

    #[cfg(target_os = "linux")]
    {
        let mut vars = Vec::new();
        for var in ["DISPLAY", "XAUTHORITY", "XDG_RUNTIME_DIR", "WAYLAND_DISPLAY"] {
            if let Ok(val) = std::env::var(var) {
                vars.push((var.to_string(), val));
            }
        }
        env_linux::save_env_to_file(&vars);
    }

    let cmd = privesc::PrivilegedCommand::new(std::path::PathBuf::from(exe)).gui(true);

    let mut result: Result<(), String> = Err("init".to_string());
    for i in 0..5 {
        xelevate_fltk::log_debug(&format!("[{:.6?}] privesc attempt {} starting...", start.elapsed(), i + 1));
        match cmd.spawn() {
            Ok(child) => {
                xelevate_fltk::log_debug(&format!("[{:.6?}] privesc spawned successfully with PID: {:?}", start.elapsed(), child.id()));
                return;
            }
            Err(e) => {
                xelevate_fltk::log_debug(&format!("[{:.6?}] privesc attempt {} failed: {}", start.elapsed(), i + 1, e));
                result = Err(e.to_string());
            }
        }
    }

    let err_msg = format!("privesc failed after 5 attempts: {}", result.unwrap_err());
    xelevate_fltk::log_debug(&err_msg);
    show_error("Elevation Error", &err_msg);
}
