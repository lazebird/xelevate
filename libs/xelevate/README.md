# xelevate

[中文](README_zh.md) | English

A cross-platform Rust library for privilege elevation with GUI support.

`xelevate` provides a simple way to detect if the current process is running with administrative (Windows) or root (Linux) privileges, and offers a mechanism to relaunch the current or another executable with elevated rights.

## Features

- **Cross-platform**: Supports Windows and Linux.
- **GUI Friendly**: 
  - On Windows, it uses the standard UAC prompt via `ShellExecuteExW`.
  - On Linux, it provides a built-in FLTK-based password dialog and uses `sudo -S` to handle elevation, ensuring it works even in graphical environments where traditional `sudo` might fail to prompt.
- **Recursive Protection**: Designed to work with common anti-recursion patterns (e.g., checking environment variables or command-line arguments).

## Usage

Add this to your `Cargo.toml`:

```toml
[dependencies]
xelevate = "0.1.0"
```

### Basic Example

```rust
use xelevate;

fn main() {
    if xelevate::is_elevated() {
        println!("Running with high privileges!");
        // Your privileged logic here
    } else {
        println!("Not elevated. Attempting to elevate...");
        let exe = std::env::current_exe().expect("Failed to get current exe path");
        match xelevate::elevate(&exe.to_string_lossy()) {
            Ok(_) => println!("Elevation process started successfully."),
            Err(e) => eprintln!("Failed to elevate: {}", e),
        }
    }
}
```

## Platform-Specific Details

### Windows
Uses `ShellExecuteExW` with the `runas` verb. If that fails (e.g., if the user cancels or the service is disabled), it attempts a fallback via PowerShell's `Start-Process -Verb RunAs`.

### Linux
Currently uses a custom FLTK dialog to capture the user's password and then executes the command via `sudo -S`. It automatically sets the `XELEVATE_ELEVATED=1` environment variable in the child process.

## Security Note
This library handles sensitive operations. Always ensure that the path passed to `elevate` is trusted. On Linux, the password captured via the GUI dialog is passed to `sudo` via stdin.

## License
Licensed under either of:
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)
at your option.
