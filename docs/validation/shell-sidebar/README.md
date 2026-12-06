# 主侧栏展开 / 图标栏 / 隐藏验证

- 版本：`0.0.0`（开发构建）
- 日期：2026-12-06
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 目标

验证主侧栏三态：展开、64px 图标栏、完全隐藏；确认刷新后保留用户选择。

## 落地

- `App.vue` 增加 `expanded / collapsed / hidden` 三态。
- 展开：完整文字 + 图标，宽度 224px。
- 收起：64px 图标栏，悬浮显示 title，保留导航与知微入口。
- 隐藏：内容全宽，左侧中部浮动按钮恢复。
- 状态写入 `localStorage` 的 `ripple.shell.sidebar`，刷新后保留。
- 新增 `AppNavIcon`，使用 `currentColor` 跟随主题与皮肤。
- 图标区分：观澜（房子）、阅读（书）、写作（笔）、统计（柱状图）、任务（清单）、设置（齿轮）、知微（星芒）。

## 验证结果

| 检查项       | 结果                                         | 证据                        |
| ------------ | -------------------------------------------- | --------------------------- |
| 展开         | 宽度 224px，完整导航                         | `expanded.png`、`result.json` |
| 收起为图标   | 宽度 64px，图标 + title                      | `collapsed.png`、`result.json` |
| 完全隐藏     | 侧栏移除，内容全宽，左侧浮动恢复按钮         | `hidden.png`、`result.json`   |
| 恢复展开     | 浮动按钮恢复为 224px                         | `result.json`               |
| 刷新持久化   | 刷新后仍为 expanded，宽度 224px              | `result.json`               |
| Rust 测试    | 106 passed                                   | `cargo test`                |
| 前端测试     | 45 passed                                    | `pnpm test`                 |
| `typecheck` / `lint` / `build` / `check:theme` | 通过            | 命令输出                    |

## 截图

- `expanded.png`：展开状态。
- `collapsed.png`：64px 图标栏。
- `hidden.png`：完全隐藏，内容全宽。

## 建议

- 默认保持展开。
- 需要保留导航但省空间时使用图标栏。
- 沉浸阅读 / 写作时使用完全隐藏。
- 不建议只做“全隐藏”而不做图标栏：隐藏后导航发现成本高，频繁切页时还要反复呼出。

## 验证后清理

- `localStorage` 已恢复为 `expanded`。
- 临时 CDP 脚本与截图在 `build/shell-verify/`，验证后删除。
- `tauri.conf.json` 的临时远程调试参数在验证后移除。
