# 阅读尺验证

- 版本：`0.0.0`（开发构建）
- 日期：2026-12-06
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 目标

把阅读尺从“跟随指针的横向色带”改为“聚焦带 + 淡化其余区域”，验证点击、拖动、可选模式、滚轮滚动、行数与淡化设置，以及浅色、深色和皮肤适配。

## 落地

- 入口：
  - More 菜单「开启阅读尺 / 关闭阅读尺」
  - 阅读设置「阅读尺」开关
- 开启后聚焦带默认居中，不再跟随鼠标。
- 聚焦带高度 = 字号 × 行高 × 聚焦行数；默认 1 行，范围 1–10。
- 带外区域用 `--ripple-canvas` 遮罩淡化，遮罩透明度 = 1 − 非聚焦行透明度。
- 操作模式：
  - 点击：左键下移、右键上移、拖动连续调整；按住 `Alt` 临时切换可选。
  - 可选：点击层 `pointer-events: none`，可正常选中、标注；按住 `Alt` 临时切换点击。
- 点击模式下滚轮转发给当前阅读表面，TXT 章末续章累计逻辑保留。
- 可关闭「淡化章节标题」与「切换过渡」。
- `readerAdapter` 的 iframe 坐标转发不再用于阅读尺，聚焦带直接叠加在 iframe 上方。
- 偏好字段：
  - `readingRuler`
  - `rulerFocusLines`
  - `rulerDimOpacity`
  - `rulerDimStickyTitle`
  - `rulerTransitionEnabled`
  - `rulerClickMode`

## 验证结果

| 检查项                 | 结果                                                                 | 证据               |
| ---------------------- | -------------------------------------------------------------------- | ------------------ |
| More 菜单入口          | 显示「开启阅读尺」                                                   | `ruler-menu.png`   |
| 默认居中               | `top 389.84px`、`height 32.30px`、`width 1056px`                     | `result.json`      |
| 点击模式               | 视觉层级：聚焦带清晰，其余正文淡化                                   | `ruler-dark.png`   |
| 左键下移               | `top 389.84 → 422.14`，正好 1 个行高                                 | `result.json`      |
| 右键上移               | `top 422.14 → 389.84`                                                | `result.json`      |
| 拖动                   | 从 `320` 拖到 `420`，`top 489.84`                                    | `result.json`      |
| 按住 Alt               | 临时切换 `select`，点击层 `pointer-events: none`                     | `result.json`      |
| 释放 Alt               | 恢复 `click`，`pointer-events: auto`                                 | `result.json`      |
| 聚焦 3 行              | 带高 `96.89px`，约等于 3 × 32.30                                     | `result.json`      |
| 可选模式               | 点击层 `pointer-events: none`，可选中文本                            | `ruler-select.png` |
| 可选模式选中           | 拖动后选中 8 个字符，弹出选区工具栏                                  | `result.json`      |
| 点击模式滚轮           | `scrollTop 0 → 220`                                                  | `result.json`      |
| 浅色主题               | 遮罩与聚焦带正常，无裸色值                                           | `ruler-light.png`  |
| 深色皮肤               | 主题 token 正常                                                      | `ruler-skin.png`   |
| 阅读设置               | 聚焦行数、非聚焦行透明度、章节标题、过渡、操作模式完整               | `ruler-settings.png` |
| 菜单关闭               | 偏好 `readingRuler: false`，聚焦带与点击层消失                       | `result.json`      |
| 前端测试               | 51 passed                                                            | `pnpm test`        |
| `pnpm build` / `check:theme` | 通过                                                          | 命令输出           |

## 截图

- `ruler-menu.png`：More 菜单入口。
- `ruler-dark.png`：深色皮肤下的点击模式。
- `ruler-light.png`：浅色主题 + 聚焦 3 行。
- `ruler-skin.png`：`bamboo` 皮肤。
- `ruler-select.png`：可选模式选中文本并弹出选区工具栏。
- `ruler-settings.png`：阅读设置中的阅读尺完整参数。

## 已知边界

- 只做横向聚焦，不做竖向阅读尺或聚光灯模式。
- 开关与参数是全局偏好，不按书籍记忆。
- 点击模式会拦截正文点击和文本选择，需要选择时切到可选模式或按住 `Alt`。
- 淡化是画布色遮罩，不是原生窗口透明度；启用背景图时会同时压暗背景图。
- 切换章节时聚焦带重新居中，不保留章节内手动位置。

## 验证后清理

- 验证使用资料库中的《龙族》TXT，未新增或删除书籍。
- 验证时临时覆盖的 `ripple.appearance` 与 `ripple.reader.preferences` 已恢复。
- 阅读尺恢复为默认关闭、聚焦 1 行、非聚焦行透明度 20%。
- 临时 CDP 脚本与截图在 `build/reader-ruler/`，验证后删除。
- `tauri.conf.json` 的临时远程调试参数在验证后移除。
