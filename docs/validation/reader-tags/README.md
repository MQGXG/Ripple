# 摘录标签与知微筛选验证

- 版本：`0.0.0`（开发构建）
- 日期：2026-12-06
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 目标

验证摘录标签的创建、去重、移除、持久化，以及知微页面的按书名 / 标签 / 关键词筛选与空状态。

## 落地

- 数据：复用 `tags`、`entity_tags`，不新增 migration。
- 后端：
  - `excerpts_set_tags` 整体替换摘录标签，忽略大小写去重，自动清理无引用标签；
  - `tags_list` 返回标签与摘录使用数；
  - `excerpts_list` 支持 `bookId`、`tagId`、`query`、`limit`，`query` 同时匹配正文与备注。
- 知微：
  - 卡片支持添加 / 移除标签；
  - 顶部支持关键词搜索、按书籍筛选、按标签筛选；
  - 标签显示使用数，筛选无结果时显示空状态与「清除筛选」。
- 阅读侧栏：
  - 摘录条目只读显示标签，编辑仍在知微。
- 测试：
  - Rust 仓储覆盖标签复用、数量统计、孤儿清理、按标签与关键词过滤；
  - Rust 服务覆盖标签去重、上下限校验与筛选；
  - 前端 schema 覆盖标签与 `Excerpt.tags`。

## 验证结果

| 检查项                                         | 结果                                    | 证据                                    |
| ---------------------------------------------- | --------------------------------------- | --------------------------------------- |
| 创建摘录                                       | `his is a syn`，locator 为 TXT 字符偏移 | `result.json`                           |
| 添加标签                                       | `重点, 阅读` 写入成功，返回按名称排序   | `result.json`                           |
| 标签去重                                       | 同批次重复名称只保留一个                | `cargo test`                            |
| 使用数                                         | 两个标签各 1 条                         | `result.json`                           |
| 标签筛选                                       | 点击「重点」仍显示该摘录                | `zhiwei-tag-filter.png`                 |
| 关键词命中                                     | 搜索 `syn` 显示摘录                     | `result.json`                           |
| 关键词空结果                                   | 搜索不存在的词显示空状态                | `zhiwei-search-empty.png`               |
| 书籍筛选                                       | 选其他书籍显示空状态                    | `result.json`                           |
| 清除筛选                                       | 恢复完整列表                            | `result.json`                           |
| 刷新恢复                                       | 标签与标签筛选条仍在                    | `zhiwei-persisted.png`、`result.json`   |
| 阅读侧栏                                       | 摘录条目显示「重点」「阅读」            | `reader-sidebar-tags.png`               |
| 移除标签                                       | 移除「阅读」后仅剩「重点」              | `zhiwei-tag-removed.png`、`result.json` |
| 控制台错误                                     | 0                                       | `result.json`                           |
| Rust 测试                                      | 77 passed                               | `cargo test`                            |
| 前端测试                                       | 39 passed                               | `pnpm test`                             |
| `clippy -D warnings`                           | 通过                                    | 命令输出                                |
| `typecheck` / `lint` / `build` / `check:theme` | 通过                                    | 命令输出                                |

## 截图

- `zhiwei-tags.png`：添加标签后的摘录卡片与标签筛选条。
- `zhiwei-tag-filter.png`：按「重点」筛选。
- `zhiwei-search-empty.png`：关键词无结果的空状态。
- `zhiwei-persisted.png`：刷新后标签保留。
- `zhiwei-tag-removed.png`：移除「阅读」后的标签集合。
- `reader-sidebar-tags.png`：阅读侧栏只读显示标签。

## 已知边界

- 标签仅有名称，不支持颜色、重命名与标签管理页。
- 单条摘录最多 8 个标签，每个标签最长 24 字。
- 知微最多展示 200 条，排序固定为创建时间倒序。
- 知微中备注只读，编辑入口在阅读侧栏。
- 标签筛选基于标签 ID；标签被自动清理后，筛选会回到「全部标签」。

## 验证后清理

- 验证使用 Readest 公开夹具 `readest-e2e-sample.txt`，验证后已删除。
- 未删除用户已有数据；资料库仍保留《龙族》。
- 临时 CDP 脚本与截图在 `build/reader-tags/`，验证后删除。
- `tauri.conf.json` 的临时远程调试参数在验证后移除。
