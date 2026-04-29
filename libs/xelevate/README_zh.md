# xelevate

中文 | [English](README.md)

一个支持 GUI 的跨平台 Rust 提权库。

`xelevate` 提供了一种简单的方法来检测当前进程是否具有管理员（Windows）或 Root（Linux）权限，并支持以提权后的权限重新启动当前程序或其他可执行文件。

## 功能特性

- **跨平台支持**：支持 Windows 和 Linux。
- **GUI 友好**：
  - **Windows**：通过 `ShellExecuteExW` 调用标准的 UAC 提权对话框。
  - **Linux**：内置基于 FLTK 的密码输入对话框，并通过 `sudo -S` 处理提权，确保在无法直接弹出传统 `sudo` 提示的图形环境下也能正常工作。
- **防递归机制**：设计上能够与常见的防递归模式（如检查环境变量或命令行参数）无缝配合。

## 安装

在您的 `Cargo.toml` 中添加：

```toml
[dependencies]
xelevate = "0.1.0"
```

## 使用示例

### 基础用法

```rust
use xelevate;

fn main() {
    if xelevate::is_elevated() {
        println!("当前已具有高权限！");
        // 执行需要提权的操作
    } else {
        println!("权限不足，尝试提权...");
        let exe = std::env::current_exe().expect("无法获取当前可执行文件路径");
        match xelevate::elevate(&exe.to_string_lossy()) {
            Ok(_) => println!("提权进程已成功启动。"),
            Err(e) => eprintln!("提权失败: {}", e),
        }
    }
}
```

## 平台特定细节

### Windows
使用带有 `runas` 动词的 `ShellExecuteExW`。如果失败（例如用户取消或相关服务禁用），它会尝试通过 PowerShell 的 `Start-Process -Verb RunAs` 进行回退处理。

### Linux
目前使用自定义的 FLTK 对话框捕获用户密码，然后通过 `sudo -S` 执行命令。它会自动在子进程中设置 `XELEVATE_ELEVATED=1` 环境变量。

## 安全提示
本库涉及敏感的系统操作。请始终确保传递给 `elevate` 函数的路径是可信的。在 Linux 上，通过 GUI 对话框捕获的密码会通过标准输入 (stdin) 传递给 `sudo`。

## 许可证
本项目采用以下双重许可证授权：
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) 或 http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) 或 http://opensource.org/licenses/MIT)
您可以任选其一。
