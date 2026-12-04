# M0.2 数据库与错误结构验证记录

- 版本：0.0.0
- 日期：2026-12-04
- 环境：Windows / Rust 1.100.1 / SQLx 0.8.6 / SQLite（bundled）/ 缩放 100%

## 验证项

| 项 | 结果 | 证据 |
|---|---|---|
| `cargo test` | 通过 | `migrations_create_core_tables` 在内存库执行迁移 |
| `cargo check` | 通过 | 无警告 |
| `cargo fmt --check` | 通过 | 已格式化 |
| `pnpm typecheck` | 通过 | `vue-tsc --noEmit` |
| `pnpm lint` | 通过 | ESLint flat config |
| `pnpm test` | 通过 | smoke 测试 |
| `pnpm build` | 通过 | JS 184.24 kB（gzip 63.10 kB，含 Zod） |
| `pnpm tauri dev` | 通过 | `ripple.exe` Responding=True |
| 数据库文件创建 | 通过 | `%APPDATA%\app.guanlan.ripple\database\app.sqlite` |
| WAL 模式 | 通过 | 生成 `app.sqlite-wal` 与 `app.sqlite-shm` |
| 启动日志 | 通过 | `database initialized path=...` |

## 已落地内容

- `src-tauri/migrations/0001_init.sql`：24 张表、索引、`schema_version = 1`。
- `infrastructure/database/pool.rs`：连接池、`foreign_keys`、WAL、`synchronous=NORMAL`、`busy_timeout`、启动迁移。
- `error/mod.rs`：`AppError` 统一错误，输出 `{ code, message, details }`。
- `app/state.rs`：`AppState` 持有连接池与数据库路径。
- `commands/system.rs`：`system_get_app_info`、`system_get_storage_info`。
- `commands/books.rs`：`books_list` 返回软删除过滤后的书籍摘要。
- `lib.rs`：tracing 初始化、setup 中建库、command 注册。
- 前端：Zod schema 校验三个 IPC 返回值；观澜页展示运行环境、资料库、书库空状态。

## 未验证项

- 书籍 CRUD 的实际读写（当前 `books_list` 只验证空表）。
- FTS5 索引与中文分词（M1，S1-2）。
- 备份与恢复（M5）。
- SQLx 编译期 `query!` 校验（S1-4 未定，当前使用运行时 `query_as`）。
- 安装包构建。

## 遗留问题

- `AppError::Business` 暂未使用，已标注 `allow(dead_code)`，等 service 层接入。
- migration 前自动备份尚未实现，M0.3 或 M5 补齐。
- `book_files` 的 `(book_id, file_hash)` 唯一约束需在导入流程中验证是否满足业务预期。
