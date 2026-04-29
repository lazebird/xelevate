#[cfg(debug_assertions)]
pub fn log_debug(msg: &str) {
    use std::io::Write;
    use std::time::SystemTime;
    
    // 获取可执行文件所在目录，确保 xelevate-debug.log 生成在正确位置
    let log_path = if let Ok(exe) = std::env::current_exe() {
        exe.with_file_name("xelevate-debug.log")
    } else {
        std::path::PathBuf::from("xelevate-debug.log")
    };

    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)
    {
        let now = SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let _ = writeln!(file, "[{}] {}", now, msg);
    }
}

#[cfg(not(debug_assertions))]
pub fn log_debug(_msg: &str) {}
