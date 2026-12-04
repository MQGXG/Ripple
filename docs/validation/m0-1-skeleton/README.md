# M0.1 工程骨架验证记录

- 版本：0.0.0
- 日期：2026-12-04
- 环境：Windows / Node 24.22.3 / pnpm 12.26.0 / Rust 1.100.1 / 缩放 100%

## 验证项

| 项 | 结果 | 证据 |
|---|---|---|
| `pnpm install` | 通过 | 锁定 85 个核心包，esbuild 构建脚本已批准 |
| `pnpm typecheck` | 通过 | `vue-tsc --noEmit` 无输出 |
| `pnpm build` | 通过 | 43 modules，JS 96.54 kB（gzip 38.07 kB） |
| `pnpm test` | 通过 | 1 个 smoke 测试通过 |
| `pnpm lint` | 通过 | ESLint 10 flat config |
| `cargo check` | 通过 | dev profile |
| `cargo build` | 通过 | 生成 `target/debug/ripple.exe` |
| `pnpm tauri dev` | 通过 | Vite 1420 监听，`ripple.exe` 进程 Responding=True |
| `system_get_app_info` IPC | 部分验证 | 命令已注册、Rust 侧编译通过；窗口内返回值待人工确认 |

## 已落地内容

- 前端入口：`src/main.ts` 使用 SFC，不再运行时编译模板。
- 路由：`src/app/router/index.ts`，hash history。
- 状态：Pinia 在 `main.ts` 注册。
- 样式：Tailwind 4 + `@theme` 品牌 token，`src/styles/main.css`。
- IPC：`src/services/ipc/{invoke,commands}.ts` + `system_get_app_info`。
- Rust：`src-tauri/src/lib.rs` 注册 command；`capabilities/default.json` 只开 `core:default`。
- 图标：`src-tauri/icons/` 由 `docs/images/app-icon.png` 生成。
- 工程卫生：`.editorconfig`、`.gitattributes`、`eslint.config.js`、`.prettierrc`、`vitest.config.ts`、`pnpm-workspace.yaml`。

## 未验证项

- 窗口内 UI 的实际渲染与 IPC 返回值（需人工打开确认）。
- `pnpm tauri build` 安装包链路。
- 中文输入法与 Markdown 往返（见 `SPIKES.md` S0-1、S0-2）。

## 遗留问题

- 占位图标仅用于打通打包链路，正式 Logo 待设计。
- CSP 已设基础值，EPUB/PDF 资源协议的 scope 需在 M1 定稿。
- ESLint 规则暂用推荐集，后续按项目习惯收敛。
