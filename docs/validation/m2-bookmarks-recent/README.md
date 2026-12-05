# 书签与最近阅读 验证记录

- 版本：0.0.0（提交前）
- 日期：2026-12-05
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放
- 样本：`sample-alice.epub`（404.6 KB，readest 测试夹具）

## 目标

完成 M2 剩余验收项：阅读页可添加书签、查看与删除书签、点击书签回到原位置；书库显示最近阅读及进度。

## 方法

1. 导入 EPUB，打开阅读页，通过目录跳到第 1 章。
2. 打开「书签」面板，点击「添加当前位置」。
3. 读取 `bookmarks_list` 与 `reader_get_progress`，确认书签定位与阅读进度一致。
4. 重新加载页面，确认书签仍在，点击书签回到原章节。
5. 返回书库，确认「最近阅读」显示该书与百分比，并读取 `reader_get_recent`。
6. 全程采集控制台错误。

## 结果

| 检查项 | 结果 | 证据 |
|---|---|---|
| 添加书签 | 通过，CFI + 标签 `Chapter 1 - Down the Rabbit Hole` | `bookmarks-result.json` |
| 书签面板 | 显示标签、创建时间、删除按钮 | `bookmarks.png` |
| 书签列表 | 1 条 | `bookmarks-result.json` |
| 刷新保留 | 通过，书签仍在 | `bookmarks-result.json` |
| 点击书签 | 回到 `main0.xml` 对应章节 | `bookmarks-result.json` |
| 最近阅读 | 1 本，进度 2% | `bookmarks-result.json`、`library-recent.png` |
| 控制台错误 | 0 | `bookmarks-result.json` |
| Rust 测试 | 58 passed | `cargo test` |
| 前端测试 | 20 passed | `pnpm test` |

## 实现要点

- `bookmarks` 表使用软删除；书签按书查询、按创建时间倒序。
- 书签保存 `locator_json`，与阅读进度使用同一套 `epub` / `pdf` / `text` 定位结构。
- 标签按当前模式生成：EPUB 用目录标题，PDF 用「第 X / Y 页」，文本用章节标题。
- 阅读页书签面板与目录面板互斥，右侧滑出；支持添加、跳转、删除。
- 最近阅读来自 `reading_progress.last_read_at`，只返回未软删除书籍，按最后阅读时间倒序。
- 书库页读取最近 5 本，显示标题与百分比。

## 未验证项

- 书签重命名、排序、批量删除。
- 大量书签（数百条）的滚动与虚拟化。
- TXT / PDF 书签的端到端点击跳转（共用定位逻辑，本次以 EPUB 验证）。
- 最近阅读分页与「查看全部」页面。
- 125% / 150% / 175% 缩放与生产打包模式。

## 遗留问题

- 书签删除没有二次确认。
- 最近阅读目前只在书库页顶部展示 5 本。
- 书签与标注尚未关联，后续 M3 可把书签作为摘录入口。

## 产出

- [READER.md](../../READER.md) 书签与最近阅读
- [BACKEND.md](../../BACKEND.md) `BookmarkService`
- [IPC_API.md](../../IPC_API.md) 书签命令与 `reader_get_recent`

测试页面与 CDP 脚本位于临时 `build/m2-bookmarks/`，已清理，未入库。
