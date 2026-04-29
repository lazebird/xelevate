# Crates.io 发布方案建议 (xelevate) - 状态更新

本文档记录了 `xelevate` 库发布到 [crates.io](https://crates.io/) 的执行方案及当前进展。

## 1. 核心库 (xelevate) 准备工作 [已完成]

### 1.1 元数据完善 (`libs/xelevate/Cargo.toml`) [√]
已添加以下关键字段以符合发布标准：
- `description`: 跨平台 GUI 提权库说明。
- `license`: MIT OR Apache-2.0。
- `repository` / `homepage`: 指向项目仓库。
- `keywords` / `categories`: 增强可搜索性。
- `authors`: 已设置作者信息。

### 1.2 文档与 README [√]
- **README.md**: 英文版主文档，包含功能、示例及平台说明。
- **README_zh.md**: 中文版文档。
- **语言切换**: 两个文档顶部均已添加中英文切换链接。
- **API 文档**: `lib.rs` 及公共 API 已添加 Rustdoc 注释。

### 1.3 代码清理与重构 [√]
- **错误处理**: 定义了 `ElevationError` 枚举。
- **函数签名**: 将 `elevate` 返回类型从 `!` 改为 `Result<(), ElevationError>`。
- **逻辑优化**: 移除了库内部的 `exit()` 调用，将控制权交给调用者。
- **应用同步**: 已更新 `fltk-bin` 以适配新的 API 签名。

---

## 2. 待执行操作 (Final Steps)

### 2.1 最终验证
在发布前，建议再次运行以下命令确认无误：
```powershell
# 在 libs/xelevate 目录下
cargo check
cargo clippy -- -D warnings
cargo package --list --allow-dirty
```

### 2.2 模拟发布 (Dry Run)
验证打包是否完整及元数据是否有效：
```powershell
# 在 libs/xelevate 目录下
cargo publish --dry-run --allow-dirty
```

### 2.3 正式发布
1. **登录**: `cargo login <your-api-token>`
2. **提交更改**: 确保所有更改已提交到 Git。
3. **发布**: `cd libs/xelevate && cargo publish`

---

## 3. 工具库 (xelevate-fltk) 策略 [暂不发布]
根据最新指示，目前仅发布 `libs/xelevate` 核心库。`xelevate-fltk` 作为项目内部工具库，暂不推送到 crates.io。

---

## 4. 后续建议
- **CI/CD**: 配置 GitHub Actions 在每次 Push 时运行测试。
- **版本管理**: 遵循语义化版本 (SemVer) 规范。
- **示例补充**: 可以在 `libs/xelevate/examples` 目录下添加更多独立的演示脚本。
