# 摘录与知微验证

- 版本：`0.0.0`（开发构建）
- 日期：2026-12-06
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 目标

把选中文字保存为可回溯的摘录，并在阅读侧栏和知微页面中使用，验证数据、备注编辑、原文跳转和删除闭环。

## 落地

- 数据：使用现有 `excerpts` 表，不新增 migration。
- 后端：
  - `excerpts_list` / `excerpts_create` / `excerpts_update_note` / `excerpts_delete`；
  - `ExcerptService` 校验书名、locator、正文与备注长度；
  - 返回书名与格式，供知微页面跨书展示。
- 阅读器：
  - 选区浮条增加「摘录」；
  - 摘录后自动打开侧栏摘录页签并进入备注编辑；
  - 侧栏显示来源、正文、备注，支持保存备注、删除、点击回到原文。
- 知微：
  - `/zhiwei` 展示最近摘录；
  - 左侧栏底部「知微 · 最近摘录」和阅读侧栏「查看全部摘录」进入；
  - 「回到原文」通过 `?locator=...` 打开阅读器并定位。
- 测试：
  - Rust repository / service 覆盖创建、列表、更新备注、软删除与校验；
  - 前端 schema 测试覆盖摘录 DTO。

## 验证结果

| 检查项                                         | 结果                                                                   | 证据                            |
| ---------------------------------------------- | ---------------------------------------------------------------------- | ------------------------------- |
| 选区浮条                                       | 复制 / 高亮 / 摘录 / 批注 / 取消                                       | `excerpt-toolbar.png`           |
| 创建摘录                                       | 内容 `his is a syn`，locator `{text, chapter:0, offset:34, length:12}` | `result.json`                   |
| 侧栏                                           | 自动打开「摘录」，显示正文与备注编辑器                                 | `excerpt-sidebar.png`           |
| 保存备注                                       | `这是我留下的备注` 写入数据库                                          | `result.json`                   |
| 刷新恢复                                       | 摘录与备注仍在                                                         | `excerpt-sidebar-persisted.png` |
| 点击摘录                                       | 回到原文并打开备注编辑                                                 | `excerpt-jump.png`              |
| 知微页面                                       | 显示书名、格式、正文、备注、时间                                       | `zhiwei-page.png`               |
| 回到原文                                       | hash 带 `locator=`，定位到摘录位置                                     | `zhiwei-jump.png`               |
| 删除摘录                                       | 软删除后列表为 0                                                       | `result.json`                   |
| 控制台错误                                     | 0                                                                      | `result.json`                   |
| Rust 测试                                      | 71 passed                                                              | `cargo test`                    |
| 前端测试                                       | 39 passed                                                              | `pnpm test`                     |
| `typecheck` / `lint` / `build` / `check:theme` | 通过                                                                   | 命令输出                        |

## 截图

- `excerpt-toolbar.png`：选区浮条新增「摘录」。
- `excerpt-sidebar.png`：摘录侧栏与备注。
- `excerpt-sidebar-persisted.png`：刷新后恢复。
- `excerpt-jump.png`：点击摘录回到原文。
- `zhiwei-page.png`：知微最近摘录。
- `zhiwei-jump.png`：从知微回到原文位置。

## 已知边界

- 只有 TXT 做了本轮真实窗口闭环；EPUB / PDF 复用同一套选区 locator 与摘录接口，未重复跑摘录流程。
- 知微页面最多展示 100 条，按创建时间倒序。
- 暂不支持标签、引用关系、摘录搜索、导出和批量操作。
- 书籍被删除后摘录仍保留，但不能跳转。
- 备注只支持纯文本，不是富文本或 Markdown 渲染。

## 验证后清理

- 验证使用 Readest 公开夹具 `readest-e2e-sample.txt`，验证后已删除。
- 未删除用户已有书籍；资料库仍保留《龙族》。
- 验证时临时覆盖的 `ripple.reader.preferences` 已移除，恢复默认。
- 临时 CDP 脚本与截图在 `build/reader-excerpts/`，验证后删除。
- `tauri.conf.json` 的临时远程调试参数在验证后移除。
