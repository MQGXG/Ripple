# 独立笔记与知微笔记页签验证

- 版本：`0.0.0`（开发构建）
- 日期：2026-12-06
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 目标

验证知微新增「笔记」页签后的完整闭环：新建、编辑、删除笔记，标签创建 / 替换 / 清理，按标签与关键词筛选，刷新持久化，以及浅色、深色、皮肤三种外观。

## 落地

- 数据：复用现有 `notes`、`tags`、`entity_tags`，不新增 migration。
  - 笔记正文写入 `content_text`，`content_json` 保存 `{ type: 'markdown', text }`。
  - 标签通过 `entity_tags` 关联，`entity_type = 'note'`。
- 后端：
  - 新增 `notes_list` / `notes_create` / `notes_update` / `notes_delete`。
  - `tags_list` 增加 `entityType` 参数，默认 `excerpt`，笔记与摘录的标签计数互不混淆。
  - 标签名称规范化抽到 `application/tags.rs`，摘录与笔记共用去重、长度与数量限制。
  - 删除笔记时软删除并清理标签关联，无引用标签自动回收。
- 知微：
  - `/zhiwei` 改为「摘录 / 笔记」两个页签，页签状态写入 `?tab=notes`。
  - 笔记页签支持标题、Markdown 正文、逗号分隔标签。
  - 支持按标签筛选与标题 / 正文关键词搜索，250ms 防抖。
  - `Ctrl/Cmd + Enter` 保存，`Esc` 取消。
- 测试：
  - Rust 覆盖笔记 CRUD、软删除、标签隔离、标签清理、标题 / 正文搜索与参数校验。
  - 前端 schema 覆盖 `Note` 与 `TagUsage.count`。

## 验证结果

| 检查项                                         | 结果                                 | 证据                                  |
| ---------------------------------------------- | ------------------------------------ | ------------------------------------- |
| 笔记页签                                       | `?tab=notes` 直接进入笔记页签        | `notes-list.png`、`result.json`       |
| 空状态                                         | 首次进入显示「还没有笔记。」         | `result.json`                         |
| 新建笔记                                       | 标题、正文、两个标签保存成功         | `result.json`                         |
| 标签计数                                       | 三个标签各 1 条                      | `result.json`                         |
| 标签隔离                                       | 笔记标签不出现在摘录标签中           | `result.json`                         |
| 标签筛选                                       | 按「重点」只显示对应笔记             | `notes-tag-filter.png`、`result.json` |
| 关键词命中                                     | 搜索正文「复述」显示对应笔记         | `result.json`                         |
| 关键词空结果                                   | 搜索不存在的词显示空状态             | `notes-search-empty.png`              |
| 编辑笔记                                       | 标题改为 v2，标签由两个替换为一个    | `notes-edited.png`、`result.json`     |
| 标签清理                                       | 移除「重点」后计数归零并回收         | `result.json`                         |
| 刷新恢复                                       | 标题、标签与 `?tab=notes` 保留       | `notes-persisted.png`、`result.json`  |
| 深色模式                                       | `data-theme="dark"`，对比度正常      | `notes-dark.png`                      |
| 皮肤模式                                       | `data-skin="bamboo"`，背景与卡片可读 | `notes-skin.png`                      |
| 删除笔记                                       | 删除后列表与标签同步更新             | `notes-deleted.png`、`result.json`    |
| 控制台错误                                     | 0                                    | `result.json`                         |
| Rust 测试                                      | 89 passed                            | `cargo test`                          |
| 前端测试                                       | 40 passed                            | `pnpm test`                           |
| `clippy -D warnings`                           | 通过                                 | 命令输出                              |
| `typecheck` / `lint` / `build` / `check:theme` | 通过                                 | 命令输出                              |

## 截图

- `notes-list.png`：笔记列表与标签筛选条。
- `note-editor.png`：新建笔记编辑器。
- `notes-tag-filter.png`：按「重点」筛选。
- `notes-search-empty.png`：关键词无结果的空状态。
- `notes-edited.png`：编辑后的笔记与标签。
- `notes-persisted.png`：刷新后保留笔记与页签。
- `notes-dark.png`：深色模式。
- `notes-skin.png`：竹影皮肤。
- `notes-deleted.png`：删除「写作素材」后的列表。

## 已知边界

- 笔记当前是 Markdown 文本编辑器，不是 M4 的富文本写作系统。
- 笔记排序固定为更新时间倒序，不做手动排序与置顶。
- 笔记在知微中编辑，尚未进入阅读侧栏。
- 暂不支持引用关系、笔记导出、版本历史与批量操作。
- 标签只有名称，不支持颜色、重命名与独立管理页。
- 知微每个页签最多展示 200 条。

## 验证后清理

- 验证创建的笔记已全部删除，笔记标签随之清空。
- 摘录标签为空，未改动用户已有数据；资料库仍保留《龙族》。
- 外观设置已恢复为验证前的 `light / ink-wash`。
- 临时 CDP 脚本与截图在 `build/reader-notes/`，验证后删除。
- `tauri.conf.json` 的临时远程调试参数在验证后移除。
