# 阅读器命令层、More 菜单与快捷键验证

- 版本：`0.0.0`（开发构建）
- 日期：2026-12-06
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 目标

把阅读器快捷键从零散 `keydown` 收进统一命令层，并让 More 菜单、工具提示和键盘绑定共用同一份命令定义。

## 落地

- 新增 `readerCommands.ts`：
  - 命令类型：`id`、`label`、`keys`、`when`、`allowInEditable`、`run`；
  - `Mod` 跨平台映射：Windows `Ctrl`，macOS `⌘`；
  - 输入框、textarea、select、contenteditable 保护；
  - 组合键匹配、IME 保护、`defaultPrevented` 保护；
  - 统一窗口 `keydown` 监听。
- 迁移现有快捷键：
  - 下一页：`→` / `PageDown`
  - 上一页：`←` / `PageUp`
  - 侧栏：`Ctrl/Cmd+B`
  - 阅读设置：`Ctrl/Cmd+,`
  - 全屏：`F11`
  - 关闭浮层：`Esc`
- 新增 `ReaderMoreMenu.vue`：
  - 切换侧栏
  - 阅读设置
  - 章节规则（TXT / Markdown）
  - 全屏
  - 固定 / 取消固定工具栏
  - 菜单显示快捷键、当前状态和禁用条件。
- EPUB iframe 的 `keydown` 转发到主窗口，阅读 EPUB 时快捷键也能生效。
- 快捷键自定义、冲突检测和设置页仍后置。

## 验证结果

| 检查项                       | 结果                            | 证据                      |
| ---------------------------- | ------------------------------- | ------------------------- |
| More 菜单                    | 5 个命令，带快捷键与勾选状态    | `more-menu.png`           |
| 菜单快捷键显示               | `Ctrl+B` / `Ctrl+,` / `F11`     | `result.json`             |
| `Ctrl+B`                     | 打开阅读侧栏                    | `sidebar-shortcut.png`    |
| `Esc`                        | 关闭侧栏                        | `result.json`             |
| `Ctrl+,`                     | 打开阅读设置                    | `settings-shortcut.png`   |
| `Esc`                        | 关闭阅读设置                    | `result.json`             |
| 输入框保护                   | `isEditableTarget` 识别输入控件 | `readerCommands` 单元测试 |
| 控制台错误                   | 0                               | `result.json`             |
| 前端测试                     | 33 passed                       | `pnpm test`               |
| `pnpm build` / `check:theme` | 通过                            | 命令输出                  |

## 截图

- `more-menu.png`：More 菜单与快捷键显示。
- `sidebar-shortcut.png`：`Ctrl+B` 打开侧栏。
- `settings-shortcut.png`：`Ctrl+,` 打开阅读设置。

## 已知边界

- 快捷键自定义、冲突检测、快捷键速查表和持久化尚未实现。
- More 菜单暂时只放阅读器命令，不包含书库/写作命令。
- EPUB iframe 转发的是合成 `keydown`，不包含原生输入法组合过程；已过滤 `isComposing`。
- F11 的真实全屏行为依赖 Tauri/WebView2；本轮验证了命令绑定，未重复验证窗口全屏。
- 验证使用 Readest 公开夹具 `readest-e2e-sample.txt`，仅用于验证，验证后删除测试书籍；未删除用户已有书籍。

## 验证后清理

- 临时 CDP 脚本与截图在 `build/reader-commands/`，验证后删除。
- 不删除用户已有资料库数据。
- `tauri.conf.json` 的临时远程调试参数在验证后移除。
