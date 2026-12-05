# 阅读尺验证

- 版本：`0.0.0`（开发构建）
- 日期：2026-12-06
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 目标

提供横向阅读尺，帮助在长行正文中跟踪当前行，并验证 TXT 与 EPUB iframe 两种指针来源。

## 落地

- 入口：
  - More 菜单「开启阅读尺 / 关闭阅读尺」
  - 阅读设置「阅读尺」开关
- 指针进入正文后显示 36px 高色带与中线，位置跟随指针 Y 坐标。
- 指针移到 Header、Footer、侧栏、菜单或搜索面板时隐藏。
- TXT / Markdown / PDF 使用阅读页 `pointermove`。
- EPUB iframe 把内部坐标换算成主窗口坐标后通过自定义事件转发。
- 状态保存在 `ripple.reader.preferences` 的 `readingRuler`，默认关闭。
- 颜色只使用语义 `accent` token 的透明度。

## 验证结果

| 检查项                       | 结果                                       | 证据                        |
| ---------------------------- | ------------------------------------------ | --------------------------- |
| More 菜单入口                | 显示「开启阅读尺」                         | `reader-ruler-menu.png`     |
| 开启                         | 偏好 `readingRuler: true`                  | `result.json`               |
| TXT 色带                     | `top 282px`、`width 1056px`、`height 36px` | `reader-ruler-txt.png`      |
| 指针移到 Header              | 色带隐藏                                   | `result.json`               |
| 阅读设置开关                 | 显示「阅读尺 已开启」                      | `reader-ruler-settings.png` |
| EPUB iframe                  | 指针在 iframe 内也能显示，`top 382px`      | `reader-ruler-epub.png`     |
| 菜单关闭                     | 偏好 `readingRuler: false`，色带消失       | `result.json`               |
| 控制台错误                   | 0                                          | `result.json`               |
| 前端测试                     | 38 passed                                  | `pnpm test`                 |
| `pnpm build` / `check:theme` | 通过                                       | 命令输出                    |

## 截图

- `reader-ruler-menu.png`：More 菜单入口。
- `reader-ruler-txt.png`：TXT 阅读尺。
- `reader-ruler-settings.png`：阅读设置中的阅读尺开关。
- `reader-ruler-epub.png`：EPUB iframe 内的阅读尺。

## 已知边界

- 只做横向跟踪，不做竖向阅读尺、聚光灯或固定行模式。
- 开关是全局偏好，不按书籍记忆。
- 指针离开正文立即隐藏。
- 阅读尺不参与搜索高亮、标注或选区，仅视觉辅助。

## 验证后清理

- 验证使用 Readest 公开夹具 `readest-e2e-sample.txt` 与 `orientation-bilingual.epub`（标题 `The Shop on the Corner`），验证后已删除。
- 未删除用户已有书籍；资料库仍保留《龙族》。
- 验证时临时覆盖的 `ripple.reader.preferences` 已移除，恢复默认。
- 临时 CDP 脚本与截图在 `build/reader-ruler/`，验证后删除。
- `tauri.conf.json` 的临时远程调试参数在验证后移除。
