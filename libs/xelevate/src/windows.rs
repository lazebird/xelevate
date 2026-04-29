use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use crate::ElevationError;

#[link(name = "shell32")]
extern "system" {
    fn IsUserAnAdmin() -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetLastError() -> u32;
    fn WaitForSingleObject(hHandle: *mut std::ffi::c_void, dwMilliseconds: u32) -> u32;
    fn CloseHandle(hObject: *mut std::ffi::c_void) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteExW(lpExecInfo: *mut SHELLEXECUTEINFOW) -> i32;
}

#[allow(non_snake_case, clippy::upper_case_acronyms)]
#[repr(C)]
struct SHELLEXECUTEINFOW {
    cbSize: u32,
    fMask: u32,
    hwnd: *mut std::ffi::c_void,
    lpVerb: *const u16,
    lpFile: *const u16,
    lpParameters: *const u16,
    lpDirectory: *const u16,
    nShow: i32,
    hInstApp: *mut std::ffi::c_void,
    lpIDList: *mut std::ffi::c_void,
    lpClass: *const u16,
    hkeyClass: *mut std::ffi::c_void,
    dwHotKey: u32,
    hIconOrMonitor: *mut std::ffi::c_void,
    hProcess: *mut std::ffi::c_void,
}

const SEE_MASK_NOCLOSEPROCESS: u32 = 0x00000040;
const SW_SHOWNORMAL: i32 = 1;
const INFINITE: u32 = 0xFFFFFFFF;

/// Returns true if the current process is running with administrator privileges.
pub fn is_elevated() -> bool {
    unsafe { IsUserAnAdmin() != 0 }
}

/// Attempts to elevate the specified executable using `ShellExecuteExW` with the `runas` verb.
/// 
/// If `ShellExecuteExW` fails with an access denied error (usually indicating the user
/// cancelled the UAC prompt), it attempts a fallback via PowerShell's `Start-Process`.
pub fn elevate(exe: &str) -> Result<(), ElevationError> {
    use std::process::Command;

    // Windows 提权保持使用 runas，但移除 --elevated 参数，改用环境变量 XELEVATE_ELEVATED
    let exe = exe.strip_prefix(r"\\?\").unwrap_or(exe);

    // 设置环境变量以便新进程能够识别已提权
    std::env::set_var("XELEVATE_ELEVATED", "1");

    let operation: Vec<u16> = OsStr::new("runas").encode_wide().chain(std::iter::once(0)).collect();
    let file: Vec<u16> = OsStr::new(exe).encode_wide().chain(std::iter::once(0)).collect();
    // 不再传递 --elevated 参数
    let parameters: Vec<u16> = OsStr::new("").encode_wide().chain(std::iter::once(0)).collect(); 
    let directory_str = std::path::Path::new(exe).parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|| ".".to_string());
    let directory: Vec<u16> = OsStr::new(&directory_str).encode_wide().chain(std::iter::once(0)).collect();

    let mut exec_info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        hwnd: std::ptr::null_mut(),
        lpVerb: operation.as_ptr(),
        lpFile: file.as_ptr(),
        lpParameters: parameters.as_ptr(),
        lpDirectory: directory.as_ptr(),
        nShow: SW_SHOWNORMAL,
        hInstApp: std::ptr::null_mut(),
        lpIDList: std::ptr::null_mut(),
        lpClass: std::ptr::null(),
        hkeyClass: std::ptr::null_mut(),
        dwHotKey: 0,
        hIconOrMonitor: std::ptr::null_mut(),
        hProcess: std::ptr::null_mut(),
    };

    let result = unsafe {
        let res = ShellExecuteExW(&mut exec_info);
        if res != 0 {
            if !exec_info.hProcess.is_null() {
                WaitForSingleObject(exec_info.hProcess, INFINITE);
                CloseHandle(exec_info.hProcess);
            }
            Ok(())
        } else {
            let last_error = GetLastError() as i32;
            if last_error == 5 {
                // Access denied usually means user cancelled, but we try fallback
                let ps_command = format!("Start-Process -FilePath '{}' -Verb RunAs", exe);
                match Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", &ps_command]).status() {
                    Ok(s) if s.success() => Ok(()),
                    _ => Err(ElevationError::Cancelled),
                }
            } else {
                Err(ElevationError::Failed(format!("ShellExecuteExW failed with code {}", last_error)))
            }
        }
    };

    result
}
