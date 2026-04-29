# xelevate 实现计划 (最终版)

**Goal:** 建立高内聚、依赖隔离的 Rust Workspace 提权验证框架。

---

### Task 1: 工作空间构建 (已完成)
- [x] 初始化根 Cargo.toml (Workspace 配置)
- [x] 创建 `libs/xelevate-lib` 库模块
- [x] 创建 `apps/` 下三个独立的测试应用目录

### Task 2: 方案集成 (已完成)
- [x] **elevated-command**：完成 `apps/elevated-command` 的库集成，实现自动提权逻辑。
- [x] **privesc (privesc crate)**：在 `apps/privesc` 中正确调用 `privesc` crate 的 GUI 提权接口。
- [x] **xelevate (手动实现)**：实现纯净的原生对照方案。

### Task 3: 系统稳健性校验 (已完成)
- [x] **递归防范**：所有入口实现原子权限检测。
- [x] **环境一致性**：注入 GUI 环境变量 (DISPLAY/XAUTHORITY)。
- [x] **错误反馈**：实现全局统一的 `show_error` 弹窗反馈机制。

### Task 4: 编译验证 (已完成)
- [x] 通过 `cargo build --workspace` 进行全量构建，确保无编译告警。
