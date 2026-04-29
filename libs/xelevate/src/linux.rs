use std::process::{Command, Stdio};
use std::io::Write;
use crate::debug::log_debug;
use crate::auth::request_password;
use crate::ElevationError;

/// Returns true if the current process is running with root privileges (UID 0).
pub fn is_elevated() -> bool {
    unsafe { libc::getuid() == 0 }
}

/// Attempts to elevate the specified executable using `sudo -S`.
/// 
/// This function will prompt the user for their password using a GUI dialog
/// and then attempt to relaunch the executable with root privileges.
/// 
/// If successful, the new process is spawned and the current process may
/// continue or exit depending on the implementation.
pub fn elevate(exe: &str) -> Result<(), ElevationError> {
    // 获取密码
    let password = match request_password() {
        Some(p) => p,
        None => return Err(ElevationError::Cancelled), // 用户取消
    };

    // 构建 sudo -S 命令，使用环境变量传递防递归标记
    let mut child = Command::new("sudo")
        .arg("-S")
        .arg("-k")
        .env("XELEVATE_ELEVATED", "1")
        .arg(exe)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| ElevationError::Failed(format!("Failed to spawn sudo: {}", e)))?;

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(format!("{}\n", password).as_bytes());
    }

    match child.wait_with_output() {
        Ok(out) => {
            if out.status.success() {
                Ok(())
            } else {
                let err = String::from_utf8_lossy(&out.stderr);
                log_debug(&format!("Sudo failed: {}", err));
                Err(ElevationError::Failed(err.into_owned()))
            }
        }
        Err(e) => {
            log_debug(&format!("Sudo error: {}", e));
            Err(ElevationError::Failed(e.to_string()))
        }
    }
}
