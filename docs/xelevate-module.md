# xelevate 模块结构文档

## 项目概览

跨平台 GUI 提权库，支持 Windows 和 Linux。

## 架构升级记录 (2026-04-29)

### 环境传递机制升级
项目移除了通过命令行参数还原环境变量的机制（原 `restore_env_from_args` 和 `collect_env_args`），改用 `/tmp/fltk-privesc.env` 临时文件传递方案。
*   **解决问题**：消除了命令行参数注入风险，防止敏感环境变量（如 `XAUTHORITY`）暴露在进程列表中。
*   **实现方式**：在 Linux 下由父进程将环境变量写入 `/tmp/fltk-privesc.env`，子进程启动后读取并删除该文件。

## 目录结构

```
xelevate/
├── libs/
│   ├── xelevate/               # 自定义提权库
│   └── xelevate-fltk/          # GUI 库
├── apps/
│   ├── fltk-bin/
│   ├── fltk-ec/
│   └── fltk-privesc/           # 内含 env_linux.rs 处理环境
└── docs/
```

## 库说明

### xelevate (自定义提权库)

纯提权接口，无 GUI 依赖。

#### 接口

| 函数 | 签名 | 用途 |
|------|------|------|
| `is_elevated` | `() -> bool` | 检测是否已提权 |
| `elevate` | `(exe: &str) -> i32` | 执行提权 |

---

### xelevate-fltk (GUI 库)

提供 GUI 辅助接口与调试支持。

#### 接口

| 函数 | 签名 | 用途 |
|------|------|------|
| `run` | `(title: &str)` | 运行 GUI 主窗口 |
| `get_exe_path` | `() -> String` | 获取可执行文件路径 |
| `log_debug` | `(msg: &str)` | 写入 debug.log |
| `show_error` | `(title: &str, msg: &str)` | 错误对话框 |
| `should_elevate` | `() -> bool` | 重复检测 |

---

## 应用模块与环境变量传递

| 应用 | 环境变量处理 |
|------|--------------|
| fltk-bin | 无 (仅通过参数判断) |
| fltk-ec | 无 (直接启动) |
| fltk-privesc | Linux下通过 `/tmp/fltk-privesc.env` 传递 |

---

## 编译

```bash
cargo build --workspace
```