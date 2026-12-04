# M0.3 资料库与文件存储验证记录

- 版本：0.0.0
- 日期：2026-12-04
- 环境：Windows / Rust 1.100.1 / SQLx 0.8.6 / 缩放 100%

## 验证项

| 项 | 结果 | 证据 |
|---|---|---|
| `cargo test` | 通过 | 6 个测试全通过 |
| `cargo clippy --all-targets -- -D warnings` | 通过 | 无警告 |
| `cargo fmt --check` | 通过 | 已格式化 |
| `pnpm typecheck` | 通过 | `vue-tsc --noEmit` |
| `pnpm lint` | 通过 | ESLint flat config |
| `pnpm test` | 通过 | smoke 测试 |
| `pnpm build` | 通过 | JS 186.08 kB（gzip 63.48 kB） |
| `pnpm tauri dev` | 通过 | `ripple.exe` Responding=True |
| 目录创建 | 通过 | `backups/`、`cache/`、`database/`、`library/`、`logs/` |
| library 子目录 | 通过 | `books/`、`attachments/`、`covers/`、`exports/` |
| 启动日志 | 通过 | `storage initialized database=... library=...` |

## 新增测试

| 测试 | 覆盖 |
|---|---|
| `layout::tests::rejects_parent_dir` | 拒绝 `../` 路径穿越 |
| `layout::tests::resolves_relative_path` | 相对路径落在 `books/` 下 |
| `storage::tests::hash_is_stable` | 同一文件哈希稳定 |
| `storage::tests::import_copies_file_into_library` | 复制到 library 并返回大小 |
| `storage::tests::import_rejects_path_escape` | 导入时拒绝越界路径 |

## 已落地内容

- `StorageLayout`：统一目录布局，启动时创建。
- `FileStorageService`：SHA-256、临时文件、原子重命名、`pending_cleanup`。
- `BookRepository`：软删除过滤的列表与计数。
- `BookService`：application 层编排。
- `system_get_storage_info`：返回数据库、资料库根、各子目录与书籍数量。
- 前端：资料库与目录结构展示，Zod 校验扩展字段。

## 未验证项

- 真实书籍导入（文件对话框、EPUB 解析、写库）属于 M2。
- `FileStorageService::remove_or_queue` 的失败重试路径未在真实权限错误下验证。
- 符号链接指向库外的场景未测试。

## 遗留问题

- `exports_dir`、`logs_dir`、`resolve_in_root`、`ImportOutcome` 暂未被业务使用，已标注 `allow(dead_code)`，M2 接入后移除。
- 路径安全目前是组件级校验；文件存在后仍建议补一次 `canonicalize` 前缀检查。
