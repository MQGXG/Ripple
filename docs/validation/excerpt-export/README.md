# 摘录导出与批量操作验证

- 版本：`0.0.0`（开发构建）
- 日期：2026-12-06
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 目标

验证知微摘录页签的多选、批量加标签、批量删除，以及按当前筛选导出 Markdown / JSON。

## 落地

- 后端新增：
  - `excerpts_delete_many`：一次最多 200 条，先校验全部存在再逐条软删除，并清理标签与引用。
  - `excerpts_add_tags_many`：批量合并标签，保留原标签，单条仍限制 8 个。
  - `excerpts_export`：按当前书籍 / 标签 / 关键词导出 Markdown 或 JSON，最多 5,000 条。
  - 导出路径由前端保存对话框选择；后端校验路径、格式与父目录。
- 知微摘录页签新增：
  - 每张卡片左侧复选框；顶部「全选 / 取消全选」。
  - 选中后显示批量工具栏：批量加标签、删除、取消。
  - 「导出」菜单提供 Markdown / JSON，使用当前筛选条件。
  - 操作成功显示条数提示。
- 删除摘录时同步清理 `entity_tags` 与无引用标签，修复旧数据残留。
- 权限：`tauri.conf.json` 能力新增 `dialog:allow-save`。

## 验证结果

| 检查项             | 结果                                             | 证据                                    |
| ------------------ | ------------------------------------------------ | --------------------------------------- |
| 多选与全选         | 3 条摘录全部选中，工具栏显示「已选 3 条」        | `excerpts-selected.png`                 |
| 批量加标签         | 3 条均新增「批量验证」「重点」                   | `excerpts-selected.png`、`result.json`  |
| 导出菜单           | 显示 Markdown / JSON 两项                        | `excerpts-export-menu.png`              |
| Markdown 导出      | 3 条，含标题、书名、引用、备注与标签             | `result.json`                           |
| JSON 导出          | 3 条，含 bookTitle、content、tags 等字段         | `result.json`                           |
| 批量删除           | 删除 3 条，列表清空，标签计数归零                | `excerpts-empty.png`、`result.json`     |
| 标签清理           | 删除后 `tags_list` 为空                          | `result.json`                           |
| Rust 测试          | 99 passed                                        | `cargo test`                            |
| 前端测试           | 41 passed                                        | `pnpm test`                             |
| `clippy` / `fmt`   | 通过                                             | 命令输出                                |
| `typecheck` / `lint` / `build` | 通过                                | 命令输出                                |
| `check:theme`      | 通过                                             | 命令输出                                |

## 截图

- `excerpts-select.png`：带复选框的摘录列表与导出入口。
- `excerpts-selected.png`：全选后的批量工具栏与批量标签结果。
- `excerpts-export-menu.png`：Markdown / JSON 导出菜单。
- `excerpts-empty.png`：批量删除后的空状态与成功提示。

## 已知边界

- 批量操作一次最多 200 条；导出最多 5,000 条。
- 批量操作逐条校验，若中途出现数据库错误可能部分完成；正常路径已验证。
- 导出是当前筛选结果的快照，不包含被软删除的摘录。
- 导出不会自动打开文件或文件夹。
- 批量加标签只追加，不覆盖原标签；超过 8 个时整批拒绝。

## 验证后清理

- 验证创建的 3 条摘录与两个标签已删除，资料库仍保留《龙族》。
- 导出的临时 Markdown / JSON 位于 `build/export-verify/`，随临时目录删除。
- 临时 CDP 脚本与截图在 `build/export-verify/`，验证后删除。
- `tauri.conf.json` 的临时远程调试参数在验证后移除。
