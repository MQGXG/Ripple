# 结构基线记录

> 记录日期：2026-12-07
> 基线提交：`ac84770`（阶段 A 改动前）
> 用途：后续结构调整的对比基准。每完成一个阶段，重新记录一次并注明提交号。

## 1. 质量命令结果

本地环境：Node 24.22.3 / pnpm 12.26.0 / rustc 1.100.1 / cargo 1.100.1。

| 命令 | 结果 |
|---|---|
| `pnpm typecheck` | 通过 |
| `pnpm lint` | 通过 |
| `pnpm test` | 通过（5 个文件，52 个用例） |
| `pnpm check:theme` | 通过 |
| `pnpm check:structure` | 0 错误，4 提示（阶段 A 引入，仅报告不阻断） |
| `pnpm build` | 通过（存在 ReaderPage chunk > 500 kB 的既有告警） |
| `cargo fmt --check` | 通过 |
| `cargo clippy --all-targets -- -D warnings` | 通过 |
| `cargo test` | 通过（119 个用例） |

## 2. 规模指标

| 指标 | 数值 |
|---|---|
| 前端 `.vue` + `.ts` 文件 | 90 |
| 前端代码行数 | 17377 |
| Rust `.rs` 文件 | 103 |
| Rust 代码行数 | 13809 |
| `ReaderPage.vue` 行数 | 4741 |
| IPC 命令数（前端 `commands.ts`） | 64 |
| IPC 命令数（后端 `invoke_handler`） | 64 |

## 3. 结构性提示（来自 `check:structure`）

- 超长文件：
  - `src/features/reader/pages/ReaderPage.vue` 4741 行（阈值 1500）
  - `src-tauri/src/infrastructure/parsers/epub.rs` 928 行（阈值 800）
  - `src-tauri/src/application/excerpts.rs` 870 行（阈值 800）
  - `src-tauri/src/application/import.rs` 820 行（阈值 800）
- 阶段 A 之前存在的同名文件与目录冲突（阶段 B 已删除空目录后清零）：
  - `src-tauri/src/application/reader.rs` 与 `application/reader/`
  - `src-tauri/src/domain/annotation.rs` 与 `domain/annotation/`

## 4. 测试覆盖缺口

- 前端测试仅 5 个纯函数测试文件：`assets`、`format`、`ipc`、`reader`、`smoke`，`ipc.test.ts` 只覆盖少量 schema。
- `tests/integration/` 仅含 `.gitkeep`，无集成测试。
- 无组件测试、无 Store 测试、无 E2E。
- 无 `.github/` CI（阶段 A 已新增 `.github/workflows/quality.yml`）。

## 5. 对照用途

- 阶段 B 完成后应保持：质量命令全通过、IPC 命令数 64:64、前端测试 52 个用例不减少。
- 阶段 C 之后应新增：事务回滚测试、批量操作原子性测试。
- 阶段 E 完成后应达成：`ReaderPage.vue` < 1000 行，且冒烟清单无回归。
