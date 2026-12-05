# 主题切换与预设皮肤 验证记录

- 版本：0.0.0（提交前）
- 日期：2026-12-05
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 目标

在已统一的 token / 组件层上接入主题切换与预设水墨皮肤，验证切换、持久化、恢复默认，以及背景皮肤对应用界面的影响。

## 方法

1. 设置页新增「外观」卡片：浅色 / 深色 / 跟随系统，以及宣纸、水墨云烟、竹影清风、千里江山四个皮肤。
2. 切换深色、浅色，读取 `html[data-theme]`、根节点背景与侧栏计算样式。
3. 选择「水墨云烟」，分别在浅色与深色下截图，检查背景图、侧栏透明与卡片可读性。
4. 重新加载页面，确认主题与皮肤持久化。
5. 点击「恢复默认」，确认回到浅色 + 宣纸。
6. 采集控制台错误。

## 结果

| 检查项 | 结果 | 证据 |
|---|---|---|
| 初始外观 | 浅色 / 宣纸，无背景图 | `skin-result.json` |
| 深色主题 | `data-theme=dark`，侧栏 `rgb(26,29,33)` | `settings-dark.png` |
| 水墨皮肤（浅色） | `data-skin=ink-wash`，背景图生效，侧栏半透明 | `settings-ink-light.png`、`home-ink-light.png` |
| 水墨皮肤（深色） | 深色遮罩 + 水墨底纹 | `home-ink-dark.png` |
| 刷新持久化 | 仍为深色 + 水墨云烟 | `skin-result.json` |
| 恢复默认 | 回到浅色 / 宣纸，背景图移除 | `skin-result.json` |
| 控制台错误 | 0 | `skin-result.json` |
| Rust 测试 | 66 passed | `cargo test` |
| 前端测试 | 24 passed | `pnpm test` |
| `pnpm build` | 通过 | 构建输出 |
| `pnpm check:theme` | 通过 | 命令输出 |

## 实现要点

- `src/theme/skins.ts`：皮肤清单，背景图通过 `import.meta.glob` 加载。
- `src/theme/useAppearance.ts`：主题、皮肤、系统深色监听、背景样式、侧栏透明度、localStorage 持久化。
- `src/App.vue`：根节点应用背景图，侧栏在皮肤模式下使用半透明背景。
- 设置页「外观」卡片：主题分段按钮、皮肤缩略图、选中态、恢复默认。
- 预设底纹为项目内原创 SVG（水墨云烟、竹影清风、千里江山），不使用参考项目素材。
- 背景图在浅色下有米色遮罩，深色下有墨色遮罩，保证正文可读性。

## 未验证项

- 「跟随系统」在真实系统主题变化下的自动切换。
- 自定义背景图上传、裁切、压缩与持久化。
- EPUB iframe 与 PDF 页面内容随皮肤变化。
- 竹影清风、千里江山的单独端到端切换（本轮以水墨云烟验证）。
- 主题偏好在应用完全退出后重启的持久化（本轮验证的是页面重新加载）。
- 125% / 150% / 175% 缩放与生产打包模式。

## 遗留问题

- 自定义背景图尚未接入。
- 阅读器三层表面（应用 / EPUB iframe / PDF canvas）还未统一主题。
- 主题偏好暂存 localStorage，后续可迁移到 `app_settings`。
- 皮肤艺术仍是轻量 SVG 占位，正式发版可替换为更完整的原创素材。
- 背景图对低对比度场景需要进一步做可读性校验。

## 产出

- [UI_GUIDELINES.md](../../UI_GUIDELINES.md) 主题与皮肤规范
- [FRONTEND.md](../../FRONTEND.md) 外观状态说明
- `src/theme/skins.ts`、`src/theme/useAppearance.ts`
- `src/assets/skins/*.svg`

测试脚本位于临时 `build/theme-skins/`，已清理，未入库。
