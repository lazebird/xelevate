use fltk::prelude::*;

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn ShowWindow(hwnd: *mut std::ffi::c_void, nCmdShow: i32) -> i32;
    fn SetForegroundWindow(hwnd: *mut std::ffi::c_void) -> i32;
}

/// 强制显示窗口的辅助函数。
/// 在提权启动的情况下，某些工具（如 elevated-command）会强制子进程使用 SW_HIDE 启动。
/// 该函数通过在指定延迟后显式调用 ShowWindow 来强力恢复窗口显示。
pub fn set_force_show(delay: f64) {
    fltk::app::add_timeout3(delay, move |_| {
        if let Some(mut wind) = fltk::app::first_window() {
            #[cfg(windows)]
            {
                let hwnd = wind.raw_handle();
                if !hwnd.is_null() {
                    unsafe {
                        ShowWindow(hwnd, 5); // SW_SHOW
                        SetForegroundWindow(hwnd);
                    }
                }
            }
            wind.redraw();
        }
    });
}
