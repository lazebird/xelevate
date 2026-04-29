# xelevate 项目指导文档 (GEMINI.md)

## 项目概览
`xelevate` 是一个基于 Rust 的跨平台 GUI 提权研究项目。它旨在探索和验证在 Windows 和 Linux 平台下，如何安全地从普通用户权限提升到管理员/Root 权限并运行图形界面程序。

### 核心架构
项目采用 Rust Workspace 结构，分为库模块和应用模块：

- **libs/**
    - `xelevate`: 核心提权逻辑。封装了 Windows (`ShellExecuteExW`) 和 Linux 的原生提权调用。
    - `xelevate-fltk`: 基于 FLTK 的 GUI 工具库。包含共享的 GUI 运行逻辑、调试日志记录、提权决策分析（防递归）和 Linux 下的 Polkit Agent 检测。
- **apps/**
    - `fltk-bin`: 使用 `xelevate` 自研库实现的提权验证程序。
    - `fltk-ec`: 模拟 `elevated-command` crate 场景的提权验证程序（当前实现仍调用 `xelevate`）。
    - `fltk-privesc`: 模拟 `privesc` crate 场景的提权验证程序。

## 构建与运行

### 关键命令
- **全量构建**: `cargo build --workspace`
- **运行特定应用**: `cargo run -p fltk-bin`
- **清理项目**: `cargo clean`

### 平台特定说明
- **Windows**: 提权时会调用 `runas` 动词，如果失败会回退到 PowerShell 的 `Start-Process`。
- **Linux**: 目前 `xelevate` 库中的 `linux.rs` 仅实现了权限检测，实际提权逻辑可能依赖于底层的 `pkexec` 或 `sudo`（需进一步完善）。

## 开发约定

### 防递归机制
项目通过以下方式防止提权循环：
1. **环境变量**: 检查 `XELEVATE_ELEVATED` 环境变量。
2. **命令行参数**: 检查 `--elevated` 参数。
3. **递归深度**: 检查 `XELEVATE_DEPTH` 环境变量。
4. **父进程检测**: (Windows) 检查父进程是否为自身。

### 调试与错误反馈
- **日志**: 调试日志默认保存在可执行文件同目录下的 `debug.log` 中。
- **弹窗**: 使用 `show_error` (FLTK) 或 Windows 原生 `MessageBoxW` 提供错误反馈。

### 环境变量传递
提权时会尝试保留并传递以下环境变量以确保 GUI 正常显示：
- `DISPLAY`
- `XAUTHORITY`

## TODO / 待办事项
- [x] 完善 Linux 平台的 `xelevate::elevate` 实现（集成了 `pkexec`）。
- [ ] 在 `fltk-ec` 和 `fltk-privesc` 中真正集成对应的第三方 crate 以进行对比测试。
- [x] 增加更多自动化测试用例，特别是权限检测部分的单元测试。
