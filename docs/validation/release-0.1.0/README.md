# 0.1.0 发布准备验证

> 日期：2026-12-12
> 代码基线：`bfd83d9` + 本轮发布准备改动
> 版本：0.1.0
> 范围：备份测试稳定性、SQL 下沉、结构守卫、CI 严格模式、大文件拆分、版本与安装包准备

## 1. 本轮改动

- 备份恢复目录重命名重试从 10 次 × 50ms 提升到 40 次 × 100ms，修复 Windows 全量测试偶发 `os error 5`。
- 新增 `search_repository.rs` 与 `backup_repository.rs`，把 application 层生产 SQL 下沉到 repository。
- `check:layers` 新增“application 层不得直接编写 SQL”规则；CI 启用 `STRICT_STRUCTURE=1`、`STRICT_LAYERS=1`。
- `application/characters.rs` 拆出 `character_inputs.rs`，从 816 行降至 468 行。
- `ReaderPage.vue` 抽出 `useReaderLocatorBridge`、`useReaderStoreSync`、`useReaderPdfEffects`，从 1496 行降至 1433 行。
- 版本从 0.0.0 升至 0.1.0；新增 `docs/RELEASE.md`、ADR 0012；同步文档与依赖台账；更新 `THIRD_PARTY_NOTICES.md` 为直接依赖清单。
- 移除误提交的 Word 临时锁文件 `tests/fixtures/docx/~$rd-sample.docx`。

## 2. 自动化门禁

| 命令 | 结果 |
|---|---|
| `pnpm typecheck` | 通过 |
| `pnpm lint` | 通过 |
| `pnpm test` | 118 文件 / 640 用例通过 |
| `pnpm build` | 通过，存在 >500 kB chunk 告警 |
| `pnpm check:theme` | 通过 |
| `pnpm check:structure` | 通过，0 错误 0 提示 |
| `pnpm check:layers` | 通过，0 错误 0 提示 |
| `cargo fmt --check` | 通过 |
| `cargo clippy --all-targets -- -D warnings` | 通过 |
| `cargo test` | 325 通过 / 0 失败 / 1 忽略 |

## 3. 安装包

- 构建命令：`pnpm tauri build`
- 应用构建：`pnpm tauri build --no-bundle` 成功，产物 `src-tauri/target/release/ripple.exe`。
- 安装包打包：完整构建在下载 WiX 时网络超时，MSI / NSIS 产物未生成；需在可访问 GitHub Release 的环境重试。
- 安装 / 升级 / 卸载验证：**未执行**，需要干净的 Windows 用户环境；步骤见 [RELEASE.md](../../RELEASE.md)。

## 4. 手动冒烟

系统级手动冒烟尚未执行。发布前必须按 `docs/RELEASE.md` 第 5 节逐项检查并补充结果。

## 5. 遗留

- 安装包未签名，正式分发前需要代码签名与 SmartScreen 评估。
- 未接入自动更新。
- `THIRD_PARTY_NOTICES.md` 已列出直接依赖，传递依赖清单仍需 `license-checker` / `cargo-about` 生成。
- `WriterPage.vue` 仍为 1463 行，低于 1500 行阈值；下一次写作页扩展前建议继续拆分。
