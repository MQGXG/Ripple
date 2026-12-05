# 书籍详情 / 编辑 / 删除 / 任务中心 验证记录

- 版本：0.0.0（提交前）
- 日期：2026-12-05
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放
- 样本：`sample-alice.epub`（404.6 KB，readest 测试夹具）

## 背景

此前 `books_get`、`books_update`、`books_delete`、`tasks_list` 只有后端 IPC，没有界面。本次补齐书籍详情页、元数据编辑、删除入口与任务中心，并让删除真正清理托管文件。

## 方法

1. 清空现有书籍后重新导入 EPUB，产生一条导入任务。
2. 从书库进入「详情」，检查元数据、文件与章节。
3. 修改书名并保存，刷新页面确认持久化。
4. 进入「任务」页，确认导入任务显示为已完成 100 / 100。
5. 回到详情页删除书籍，确认书库与最近阅读清空，文件从资料库移除。
6. 全程采集控制台错误。

## 结果

| 检查项 | 结果 | 证据 |
|---|---|---|
| 详情页 | 书名、作者、出版社、语言、简介正常显示 | `book-detail.png` |
| 文件信息 | 1 个文件 | `detail-result.json` |
| 章节信息 | 14 项 | `detail-result.json` |
| 编辑保存 | 书名改为 `Alice 测试标题` | `detail-result.json` |
| 刷新持久化 | 仍为 `Alice 测试标题` | `detail-result.json` |
| 任务中心 | 导入任务，已完成，100 / 100 | `tasks.png`、`detail-result.json` |
| 删除书籍 | 书库与最近阅读清空 | `detail-result.json` |
| 文件清理 | 托管目录中文件已移除 | `detail-result.json` |
| 控制台错误 | 0 | `detail-result.json` |
| Rust 测试 | 66 passed | `cargo test` |
| 前端测试 | 21 passed | `pnpm test` |
| `pnpm build` | 通过 | 构建输出 |

## 实现要点

- 新增 `/books/:id` 详情页：元数据表单、文件列表、章节目录、阅读与删除入口。
- 新增 `/tasks` 任务页：读取 `tasks_list`，监听 `task://progress` / `completed` / `failed` 实时更新。
- 书库列表增加「详情」与「阅读」两个入口。
- 新增 `BookDeletionService`：先软删除书籍，再删除托管文件；失败写入 `pending_cleanup`。
- 删除后书籍不再出现在书库、最近阅读与详情页。
- 表单作者支持 `、`、`,`、`，`、`/`、`&` 分隔，保存前去重。
- 封面暂未提取，详情页显示书名首字占位。

## 未验证项

- 封面上传或自动提取。
- 批量删除、删除撤销、回收站。
- 任务取消、任务持久化、任务分页/筛选。
- 大量书籍时的列表分页与虚拟滚动。
- 125% / 150% / 175% 缩放与生产打包模式。

## 遗留问题

- 删除为软删除，数据库记录仍保留；后续可做回收站或定期清理。
- 任务只在当前进程内存在，重启后清空。
- 书籍详情页暂不支持编辑封面。
- 书库列表仍未分页，书籍很多时需要虚拟滚动。

## 产出

- [FRONTEND.md](../../FRONTEND.md) 页面结构
- [BACKEND.md](../../BACKEND.md) `BookDeletionService`
- [IPC_API.md](../../IPC_API.md) `books_delete` 清理语义

测试页面与 CDP 脚本位于临时 `build/m2-detail/`，已清理，未入库。
