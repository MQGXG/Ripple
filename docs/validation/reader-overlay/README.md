# 阅读器浮层工具栏验证

- 版本：`0.0.0`（开发构建）
- 日期：2026-12-05
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 目标

把阅读页顶栏、底栏从文档流中拆出来，改成覆盖在正文上的浮层：

- 默认固定显示，正文与侧栏自动避让；
- 取消固定后自动隐藏；
- 鼠标移到窗口顶部/底部边缘时重新出现；
- 隐藏后保留一个小的「工具栏」入口；
- 目录、书签、高亮、阅读设置面板不被顶栏覆盖。

## 实现

- `ReaderPage` 根节点改为 `relative overflow-hidden`。
- 顶栏与底栏改为 `absolute inset-x-0` + `z-30`，正文不再被它们占去高度。
- 新增 `chromePinned` 阅读偏好，默认 `true`，写入 `ripple.reader.preferences`。
- 顶栏新增「已固定 / 固定」按钮；`Aa` 面板新增「顶栏与底栏」设置。
- 取消固定后：
  - 顶栏向上收起、底栏向下收起；
  - 顶部/底部保留 12px 触发区；
  - 鼠标进入触发区后显示；
  - 鼠标离开顶/底栏后延迟隐藏；
  - 有面板打开时保持显示。
- 阅读偏好新增 `topInset` / `bottomInset`：
  - 固定时 EPUB iframe 和 TXT / PDF 正文增加上下留白；
  - 取消固定后正文使用完整高度；
  - 面板打开时按顶栏/底栏高度避让。

## 验证结果

| 检查项 | 结果 | 证据 |
|---|---|---|
| 顶栏定位 | `position: absolute`，`top: 0` | `result.json` |
| 底栏定位 | `position: absolute` | `result.json` |
| 固定状态 | 顶栏 / 底栏 `opacity: 1` | `pinned.png` |
| 取消固定后隐藏 | 顶栏 / 底栏 `opacity: 0` | `hidden.png` |
| 隐藏后的工具栏入口 | 「工具栏」按钮出现 | `hidden.png` |
| 顶部边缘悬停 | 顶栏重新出现，`opacity: 1` | `revealed.png` |
| 面板避让 | 顶栏底部 `45px`，目录面板顶部 `56px` | `panel.png`、`result.json` |
| 控制台错误 | 0 | `result.json` |
| 前端测试 | 29 passed | `pnpm test` |
| `pnpm build` / `check:theme` | 通过 | 命令输出 |

## 截图

- `pinned.png`：默认固定，顶栏/底栏浮在正文上。
- `hidden.png`：取消固定后隐藏，仅保留顶部「工具栏」入口。
- `revealed.png`：鼠标移到顶部边缘后顶栏和底栏出现。
- `panel.png`：目录面板从顶栏下方开始，不被覆盖。

## 已知边界

- 自动隐藏主要面向鼠标；触摸设备仍建议保持固定。
- 当前只做顶栏/底栏浮层，目录/书签/高亮仍是三个互斥面板，尚未合并成同侧栏页签。
- 没有做焦点陷阱和完整的键盘导航闭环。
- 浮层使用背景透明度与 `backdrop-blur`，在低性能设备上可能需要关闭模糊。
- 验证使用 Readest 公开夹具 `sample-alice.epub`，只用于验证，不进入 Ripple 仓库。

## 验证后清理

- 临时 CDP 脚本与截图在 `build/reader-overlay/`，验证后删除。
- 本机导入的测试书籍与资料库文件在验证后清理。
- `tauri.conf.json` 的临时远程调试参数在验证后移除。
