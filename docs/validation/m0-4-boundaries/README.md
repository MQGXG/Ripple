# M0.4 分层边界验证记录

- 版本：0.0.0
- 日期：2026-12-04
- 环境：Windows / Rust 1.100.1 / 缩放 100%

## 验证项

| 项 | 结果 | 证据 |
|---|---|---|
| `cargo test` | 通过 | 7 个测试全通过 |
| `cargo clippy --all-targets -- -D warnings` | 通过 | 无警告 |
| `cargo fmt --check` | 通过 | 已格式化 |
| `pnpm typecheck` | 通过 | `vue-tsc --noEmit` |
| `pnpm lint` | 通过 | ESLint flat config |
| `pnpm test` | 通过 | smoke 测试 |
| `pnpm build` | 通过 | JS 186.46 kB（gzip 63.63 kB） |
| `pnpm tauri dev` | 通过 | `ripple.exe` Responding=True，asset 协议注册无报错 |

## 已落地内容

| 模块 | 位置 | 内容 |
|---|---|---|
| DTO | `src-tauri/src/dto/` | `AppInfoDto`、`StorageInfoDto`、`BookSummaryDto` |
| 事件 | `src-tauri/src/events/` | `task://progress`、`task://completed`、`task://failed` 与 payload |
| 任务 | `src-tauri/src/application/tasks/` | `TaskStatus`、`TaskSnapshot`、`TaskRegistry` |
| 协议 | `src-tauri/src/infrastructure/protocol/` | `asset` 协议，scope 限定 `library/` |
| 命令 | `src-tauri/src/commands/tasks.rs` | `tasks_list` |
| 前端 | `src/services/ipc/{events,assets}.ts` | 事件监听与 asset URL 生成 |

## 边界规则

- DTO 只在 IPC 边界，不进入 domain。
- domain 不依赖 SQLx / Tauri / DTO。
- application 编排 repository、文件存储、任务注册表。
- infrastructure 提供实现，不反向依赖 application。
- command 只做参数校验、DTO 转换与错误映射。

## 未验证项

- 事件的实际发送与前端监听（M2 导入任务接入后验证）。
- asset 协议的真实文件读取与 EPUB 资源加载（M2）。
- `task_cancel` 未实现。
- 任务注册表为进程内，重启清空，未做持久化。

## 遗留问题

- `TaskRegistry` 的 `insert` / `update_progress` / `complete` / `fail` / `snapshot` 与 `TaskStatus` 暂未被业务调用，已标注 `allow(dead_code)`，M2 接入后移除。
- `events` 模块整体暂未发送事件，已标注 `allow(dead_code)`。
- asset 协议暂未做 URL 解码与流式读取，M2 补齐。
