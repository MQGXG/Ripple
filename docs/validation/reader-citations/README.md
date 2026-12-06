# 笔记引用摘录与来源回溯验证

- 版本：`0.0.0`（开发构建）
- 日期：2026-12-06
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 目标

验证「原文 → 摘录 → 笔记 → 原文」闭环：笔记可搜索并引用摘录，笔记卡片显示来源，摘录反向显示被哪些笔记引用，删除后引用清理。

## 落地

- 数据：启用现有 `citations` 表，不新增 migration。
  - 只启用 `note → excerpt`：`source_type = 'note'`、`target_type = 'excerpt'`。
  - 保存笔记时整体替换引用；删除笔记或摘录时清理对应引用。
- 后端：
  - `Note` 增加 `citations`，返回引用摘录的书名、格式、定位与正文。
  - `Excerpt` 增加 `citedBy`，返回引用它的笔记标题。
  - `notes_create` / `notes_update` 增加 `citationExcerptIds`，最多 50 条；应用层校验摘录存在且未删除。
  - 新增 `CITATION_EXCERPT_NOT_FOUND`、`CITATION_INVALID_INPUT` 错误码。
- 知微：
  - 笔记编辑器增加「引用摘录」区，可搜索、勾选、移除引用，并显示已引用状态。
  - 笔记卡片显示引用摘录、来源书名与「回到原文」。
  - 摘录卡片显示「被引用于」笔记标题，点击跳到笔记页签并按标题搜索。
- 测试：
  - Rust 覆盖引用替换、去重、顺序、软删除过滤、删除清理、缺失摘录校验与反向查询。
  - 前端 schema 覆盖 `Note.citations` 与 `Excerpt.citedBy`。

## 验证结果

| 检查项                           | 结果                                         | 证据                                                 |
| -------------------------------- | -------------------------------------------- | ---------------------------------------------------- |
| 新建笔记并引用两条摘录           | 保存成功，卡片显示「引用摘录 2 条」          | `notes-light.png`、`result.json`                     |
| 引用选择器                       | 可搜索摘录，已引用项显示「已引用」，可取消   | `notes-picker.png`、`result.json`                    |
| 笔记卡片来源                     | 显示书名 / 格式、摘录预览与「回到原文」      | `notes-light.png`、`result.json`                     |
| 编辑回填                         | 打开编辑器时两条引用已选中                   | `notes-picker.png`、`result.json`                    |
| 回到原文                         | 跳转阅读器并定位到摘录 locator               | `result.json`                                        |
| 摘录反向引用                     | 两条摘录均显示「被引用于 引用验证笔记」      | `excerpts-cited-by.png`、`result.json`               |
| 刷新恢复                         | 刷新后笔记与两条引用仍在                     | `notes-light.png`、`result.json`                     |
| 深色模式                         | `data-theme="dark"`，正文与卡片对比度正常    | `notes-dark.png`                                     |
| 皮肤模式                         | `data-skin="bamboo"`，背景与卡片可读         | `notes-skin.png`                                     |
| 删除笔记清理引用                 | 删除后摘录 `citedBy` 为空                    | `result.json`                                        |
| 删除摘录                         | 列表恢复为空，无残留测试数据                 | `result.json`                                        |
| 控制台错误                       | 交互期间 0；首次加载仅开发服务器 favicon 404 | `result.json`                                        |
| Rust 测试                        | 94 passed                                    | `cargo test`                                         |
| 前端测试                         | 40 passed                                    | `pnpm test`                                          |
| `clippy -D warnings`             | 通过                                         | 命令输出                                             |
| `typecheck` / `lint` / `build`   | 通过                                         | 命令输出                                             |
| `check:theme`                    | 通过                                         | 命令输出                                             |

## 截图

- `notes-light.png`：笔记卡片与两条引用摘录。
- `notes-picker.png`：编辑器中的引用选择器，两条摘录均为「已引用」。
- `excerpts-cited-by.png`：摘录页签的反向「被引用于」。
- `notes-dark.png`：深色模式。
- `notes-skin.png`：竹影清风皮肤。

## 已知边界

- 引用关系当前只支持「笔记 → 摘录」，不支持文档、摘录、笔记之间的多类型引用。
- 单篇笔记最多引用 50 条摘录；引用不参与笔记搜索。
- 笔记标题重复时，反向跳转按标题搜索可能命中多条。
- 书籍删除后摘录仍保留但无法跳转，引用卡片会禁用「回到原文」。

## 验证后清理

- 验证创建的笔记与两条摘录已删除，引用随笔记删除清空。
- 阅读进度已恢复为验证前的第 2 章 offset 1132；`lastReadAt` 因验证发生更新。
- 外观设置已恢复为验证前的 `light / mountains`。
- 临时 CDP 脚本与截图在 `build/reader-citations/`，验证后删除。
- `tauri.conf.json` 的临时远程调试参数在验证后移除，资料库仍保留《龙族》。
