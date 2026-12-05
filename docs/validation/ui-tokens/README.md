# 设计 Token 与基础组件 验证记录

- 版本：0.0.0（提交前）
- 日期：2026-12-05
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 目标

把散落在页面里的颜色、按钮、卡片、输入框与错误提示收敛到统一 token 和共享组件，为后续皮肤切换建立地基。

## 方法

1. 新增语义 token 与 `[data-theme="dark"]`，用 `@theme inline` 映射成 Tailwind 工具类。
2. 批量替换页面里的旧品牌别名、裸 hex、默认红与 `bg-white`。
3. 抽取 `Button` / `Card` / `Field` / `ErrorBanner` / `EmptyState` / `PageHeader`。
4. 高亮色收敛到 `src/theme/highlightColors.ts`。
5. 新增 `pnpm check:theme`，扫描裸 hex、默认调色板与旧别名。
6. 在真实 Tauri 窗口验证浅色与 `data-theme="dark"` 的计算样式与截图。

## 结果

| 检查项 | 结果 | 证据 |
|---|---|---|
| 浅色页面底色 | `rgb(247, 244, 236)` | `theme-result.json` |
| 浅色侧栏 | `rgb(240, 237, 228)` | `theme-result.json` |
| 浅色主按钮 | `rgb(74, 101, 114)` / 文字 `rgb(247, 244, 236)` | `theme-result.json` |
| 深色页面底色 | `rgb(22, 24, 27)` | `theme-result.json` |
| 深色侧栏 | `rgb(26, 29, 33)` | `theme-result.json` |
| 深色主按钮 | `rgb(127, 160, 173)` / 文字 `rgb(16, 18, 20)` | `theme-result.json` |
| 卡片表面 | 使用 `surface/60` 的半透明表面 | `home-light.png` / `home-dark.png` |
| 页面截图 | 首页、书库、详情、设置 | `home-light.png`、`home-dark.png`、`library-light.png`、`detail-light.png`、`settings-light.png` |
| `pnpm check:theme` | 通过 | 命令输出 |
| 控制台错误 | 0 | `theme-result.json` |
| Rust 测试 | 66 passed | `cargo test` |
| 前端测试 | 24 passed | `pnpm test` |
| `pnpm build` | 通过 | 构建输出 |

## 实现要点

- `src/styles/tokens.css`：原语、语义与深色变量。
- `src/styles/main.css`：`@theme inline` 映射 `canvas / surface / line / accent / danger / sidebar / pdf` 等工具类。
- `src/components/ui/`：`Button`、`Card`、`Field`、`ErrorBanner`、`EmptyState`、`PageHeader`。
- `src/components/ui/buttonStyles.ts`：按钮样式同时供 `<Button>` 与 `RouterLink` 使用。
- `src/theme/highlightColors.ts`：UI 色块与 epub.js SVG 共用同一组高亮色。
- `scripts/check-theme.mjs`：阻断裸 hex、Tailwind 默认调色板与旧品牌别名。
- 允许的例外只有 token 文件、高亮色文件与 PDF 页面白底。

## 未验证项

- EPUB iframe 与 PDF canvas 的深色主题注入（应用 UI 已可切换，阅读内容尚未）。
- 全部交互状态（hover / focus / active / disabled）在深色下的对比度审计。
- 圆角与阴影的 token 化。
- 125% / 150% / 175% 缩放下的实际像素。
- 真正的主题切换设置页与持久化。

## 遗留问题

- 阅读器三层表面（应用 / EPUB iframe / PDF canvas）需要统一的主题接口。
- 主题偏好尚未持久化到 `app_settings`。
- 圆角、阴影、字号、行距仍使用 Tailwind 默认工具类。
- 高亮色目前是固定 hex；深色模式需要按主题返回不同色值。

## 产出

- [UI_GUIDELINES.md](../../UI_GUIDELINES.md) token 与组件规范
- `src/styles/tokens.css`、`src/styles/main.css`
- `src/components/ui/`
- `scripts/check-theme.mjs`

测试脚本位于临时 `build/ui-tokens/`，已清理，未入库。
