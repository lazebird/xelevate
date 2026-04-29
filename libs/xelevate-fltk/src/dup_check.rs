use std::env;

pub fn should_elevate() -> bool {
    if env::var("XELEVATE_ELEVATED").is_ok() {
        return false;
    }
    let depth: u32 = env::var("XELEVATE_DEPTH").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    if depth >= 1 {
        return false;
    }
    !is_started_by_self()
}

fn is_started_by_self() -> bool {
    if let (Some(current), Some(parent)) = (get_process_name(), get_parent_process_name()) {
        current == parent
    } else {
        false
    }
}

fn get_process_name() -> Option<String> {
    env::current_exe().ok().and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
}

#[cfg(windows)]
fn get_parent_process_name() -> Option<String> {
    use std::ffi;

    #[allow(non_snake_case, clippy::upper_case_acronyms)]
    #[repr(C)]
    struct PROCESS_BASIC_INFORMATION {
        reserved1: *mut ffi::c_void,
        peb_base_address: *mut ffi::c_void,
        reserved2: [*mut ffi::c_void; 2],
        unique_process_id: usize,
        inherited_from_unique_process_id: usize,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn OpenProcess(desiredAccess: u32, inheritHandle: i32, processId: u32) -> *mut ffi::c_void;
        fn CloseHandle(hObject: *mut ffi::c_void) -> i32;
        fn GetModuleFileNameW(hModule: *mut ffi::c_void, lpFilename: *mut u16, nSize: u32) -> u32;
    }

    #[link(name = "ntdll")]
    extern "system" {
        fn NtQueryInformationProcess(ProcessHandle: *mut ffi::c_void, ProcessInformationClass: i32, ProcessInformation: *mut ffi::c_void, ProcessInformationLength: u32, ReturnLength: *mut u32) -> i32;
    }

    const PROCESS_QUERY_INFORMATION: u32 = 0x0400;

    unsafe {
        let current_pid = std::process::id();
        let handle = OpenProcess(PROCESS_QUERY_INFORMATION, 0, current_pid);
        if handle.is_null() {
            return None;
        }

        let mut pbi = std::mem::zeroed::<PROCESS_BASIC_INFORMATION>();
        let mut return_len: u32 = 0;
        let result = NtQueryInformationProcess(
            handle,
            0,
            &mut pbi as *mut _ as *mut ffi::c_void,
            std::mem::size_of::<PROCESS_BASIC_INFORMATION>() as u32,
            &mut return_len,
        );
        CloseHandle(handle);

        if result != 0 {
            return None;
        }

        let parent_pid = pbi.inherited_from_unique_process_id as u32;
        if parent_pid == 0 {
            return None;
        }

        let parent_handle = OpenProcess(PROCESS_QUERY_INFORMATION, 0, parent_pid);
        if parent_handle.is_null() {
            return None;
        }

        let mut name_buf = vec![0u16; 260];
        let len = GetModuleFileNameW(parent_handle, name_buf.as_mut_ptr(), 260);
        CloseHandle(parent_handle);

        if len == 0 {
            return None;
        }

        std::path::Path::new(&String::from_utf16_lossy(&name_buf[..len as usize]))
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
    }
}

#[cfg(unix)]
fn get_parent_process_name() -> Option<String> {
    use std::process::Command;
    
    let output = Command::new("ps").args(["-o", "ppid=", "-p", &std::process::id().to_string()]).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let ppid = String::from_utf8_lossy(&output.stdout).trim().parse::<u32>().ok()?;
    
    let output = Command::new("ps").args(["-o", "comm=", "-p", &ppid.to_string()]).output().ok()?;
    if output.status.success() {
        let comm = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if comm.is_empty() {
            None
        } else {
            Some(comm)
        }
    } else {
        None
    }
}
