# xelevate 项目说明文档 (最终修正版)

## 概述
xelevate 是一个研究 Windows/Linux GUI 提权机制的 Rust 工作空间项目。通过独立的应用程序验证不同提权机制的兼容性与表现。

## 结构说明
本项目采用 Rust Workspace 结构，依赖隔离与模块化：
- `libs/xelevate-lib/`：核心共享库。包含 GUI 实现 (`run`)、错误反馈接口以及路径解析工具。
- `apps/elevated-command/`：基于 `elevated-command` crate 封装的自动化提权方案。
- `apps/privesc/`：基于 `privesc` crate 的提权方案。
- `apps/xelevate/`：纯原生系统调用对照组（手动实现）。

## 提权策略
1. **elevated-command**：利用专用 crate 封装平台底层特权调用逻辑。
2. **privesc**：利用专用 crate 的图形化提权封装接口 (`PrivilegedCommand`) 进行权限管理。
3. **原生手动方案**：使用底层系统指令对照。

## 防御与鲁棒性机制
- **安全环境传递**：Linux 环境下通过 `/tmp/fltk-privesc.env` 临时文件传递 GUI 所需环境变量（如 `DISPLAY`），避免敏感信息通过进程命令行暴露，并具备自动清理机制。
- **递归防范**：所有入口程序均在 `main` 最开头进行权限状态判定（若已为特权态则跳过提权），从物理层杜绝提权逻辑循环触发。
- **错误响应**：引入通用 `show_error` 弹窗接口，用于统一反馈提权初始化或执行阶段的失败信息。

## 维护说明
- 添加新方案：在 `apps/` 下新建 crate 并加入根目录 `Cargo.toml` 的 `members`。
- 构建方式：在根目录运行 `cargo build --workspace`。
