# 阅读尺验证

- 版本：`0.0.0`（开发构建）
- 日期：2026-12-07
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 目标

把阅读尺从“固定聚焦带 + 自由滚动”改为 ColorTxt 式的滚轮整行推进与文本淡化：聚焦带保持居中，正文按行滚动，背景不压暗，章末继续滚轮进入下一章，同时不影响文本选择。实现前实际运行了 ColorTxt 3.8.14，对照其 `readerMainMonaco.css` 的 `view-line` opacity 方案。

## 落地

- 开启入口：
  - More 菜单「开启阅读尺 / 关闭阅读尺」
  - 阅读设置「阅读尺」开关
- 开启后聚焦带固定在阅读区域中央，不跟随鼠标，也不覆盖正文。
- 聚焦带高度 = 字号 × 行高 × 聚焦行数；默认 1 行，范围 1–10。
- 滚轮：
  - 每累计 `120px` 推进 1 行；大位移按整行步进。
  - 正文使用平滑滚动，聚焦带位置保持不变。
  - 反向滚轮同样生效。
  - TXT 到章末继续滚动累计 120px 后进入下一章；章首反向同理。
- 文本选择、标注、链接点击不受影响，不再有全屏点击层。
- TXT / Markdown 用 `mask-image` 对正文容器做文本遮罩：背景与背景图保持原样，只淡化文字。
- 聚焦行吸附到中心附近的真实文本行盒，避免遮罩切在半行上。
- 滚动停止后自动把最近行盒吸附到聚焦带中心；滚轮、方向键、PageUp/PageDown 和拖动滚动条都会吸附。
- 默认非聚焦行透明度 20%，与 ColorTxt 默认值一致。
- EPUB 滚动流在 iframe 内拦截 `wheel`；分页流不接管。PDF 使用相同步进；两者仍用画布遮罩。
- 可关闭「淡化章节标题」与「切换过渡」。

## 验证结果

| 检查项                 | 结果                                                       | 证据               |
| ---------------------- | ---------------------------------------------------------- | ------------------ |
| 菜单入口               | 显示「开启阅读尺」                                         | `ruler-menu.png`   |
| 初始聚焦带             | `top 389.84px`、`height 32.30px`                           | `result.json`      |
| 方向键 →               | `scrollTop 300 → 332`，正好 1 行；聚焦带 `top` 不变        | `result.json`      |
| 方向键 ←               | `scrollTop 332 → 300`                                      | `result.json`      |
| 滚轮下移一格           | `scrollTop 300 → 332`，正好 1 行；聚焦带 `top` 不变        | `result.json`      |
| 滚轮上移一格           | `scrollTop 332 → 300`                                      | `result.json`      |
| 触控板小位移           | 3 × 40px 累计为 1 行，`scrollTop 300 → 332`                | `result.json`      |
| 大位移                 | `deltaY 600` 推进 5 行，`scrollTop 332 → 494`              | `result.json`      |
| 章末继续滚动           | 到 `scrollTop 6456` 后继续滚轮，切到第 4 章，`scrollTop 0` | `result.json`      |
| 文本选择               | 无点击层，拖动选中 8 个字符                                | `result.json`      |
| 关闭阅读尺后自由滚动   | `scrollTop 0 → 120`                                        | `result.json`      |
| 点击层                 | `[data-ruler-interaction]` 不存在                          | `result.json`      |
| 文本遮罩               | `mask-image` 为 `rgba(0,0,0,0.2)`，聚焦行 alpha 为 1       | `result.json`      |
| 真实行吸附             | 遮罩清晰带 `top 282.20px`、`height 32.30px`，不再切半行    | `result.json`      |
| 滚动后自动吸附         | 行中心与聚焦带中心误差 `0.29–0.48px`                       | `result.json`      |
| 原生滚动吸附           | 手动 `scrollTop 333` 后自动回到 `342`，行中心误差 `0.29px` | `result.json`      |
| 背景                   | 聚焦带外背景保持暖纸色，不被画布遮罩压暗                   | `ruler-light.png`  |
| ColorTxt 对照          | 运行 ColorTxt 3.8.14，阅读尺 `--reader-ruler-dim: 0.2`     | 源码与运行截图     |
| 浅色主题               | 背景不变，文字淡化                                         | `ruler-light.png`  |
| 深色主题               | 遮罩与聚焦带正常                                           | `ruler-dark.png`   |
| 皮肤                   | `bamboo` 正常                                              | `ruler-skin.png`   |
| 阅读设置               | 聚焦行数、非聚焦行透明度、章节标题、过渡、滚轮说明         | `ruler-settings.png` |
| 前端测试               | 51 passed                                                  | `pnpm test`        |
| `pnpm build` / `check:theme` | 通过                                                  | 命令输出           |

## 截图

- `ruler-menu.png`：More 菜单入口。
- `ruler-light.png`：浅色主题，聚焦行清晰、其余文字淡化、背景不变。
- `ruler-dark.png`：深色主题。
- `ruler-skin.png`：`bamboo` 皮肤。
- `ruler-settings.png`：阅读尺完整参数与滚轮说明。

## 已知边界

- 聚焦带位置固定居中，不支持点击或拖动到任意行。
- 滚轮按固定行高步进，段落间距较大时可能跳过或重复一小段；遮罩会吸附到中心附近的真实行盒。
- EPUB 只接管滚动流的滚轮；分页流维持原行为。
- PDF 行高按阅读字号近似。
- TXT 文本遮罩只淡化文字，不影响背景；EPUB / PDF 仍使用画布遮罩，会同时压暗背景图。
- 只做横向聚焦，不做竖向阅读尺或聚光灯。

## 验证后清理

- 验证使用资料库中的《龙族》TXT，未新增或删除书籍。
- 阅读会话已清空，进度恢复为第 2 章 offset 1132。
- 阅读尺恢复默认关闭、聚焦 1 行、非聚焦行透明度 20%。
- 临时 CDP 脚本与截图在 `build/reader-ruler-wheel/` 与 `build/colortxt-app/`，验证后删除。
- ColorTxt 便携版与临时解压目录验证后删除，不改动 `%APPDATA%\\colortxt` 用户数据。
- `tauri.conf.json` 的临时远程调试参数在验证后移除。
