# M2.1 EPUB 导入 验证记录

- 版本：0.0.0（提交前）
- 日期：2026-12-05
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放
- 样本：`sample-alice.epub`（404.6 KB，readest 测试夹具）

## 目标

确认导入链路在真实 Tauri 窗口中可用：文件校验、SHA-256、去重、EPUB 元数据与目录解析、托管复制、数据库写入、任务事件与书库页刷新。

## 方法

1. 应用层与解析器使用合成 EPUB 做单元/集成测试（NAV、NCX、无目录三种情况）。
2. 启动真实 Tauri 应用，通过 CDP 直接调用 `books_import`，传入真实 EPUB 路径。
3. 依次调用 `books_get`、`books_get_chapters`、`books_list`、`tasks_list` 校验结果。
4. 重复导入同一文件，确认返回 `BOOK_ALREADY_IMPORTED`。
5. 重新加载页面，确认书库页显示导入结果并截图。

文件选择对话框本身未用脚本点击；测试直接向命令传入路径，插件与 capability 配置另行检查。

## 结果

| 检查项 | 结果 | 证据 |
|---|---|---|
| 导入前书籍数 | 0 | `import-result.json` |
| 导入返回 | `{ taskId, book }`，标题 `Alices Adventures in Wonderland`，作者 `Lewis Carroll`，格式 `epub` | `import-result.json` |
| `books_list` | 出现该书，1 本 | `import-result.json` |
| 章节目录 | 14 章，含 `title.xml`、`about.xml`、`main0.xml` 等 href | `import-result.json` |
| 重复导入 | `BOOK_ALREADY_IMPORTED`，消息指出已在书库 | `import-result.json` |
| 任务 | 返回的 `taskId` 在 `tasks_list` 中为 `completed`，进度 100 | `import-result.json` |
| 控制台错误 | 0 | `import-result.json` |
| 书库页 | 重新加载后显示该书，导入按钮可用 | `library-after-import.png` |
| Rust 测试 | 41 passed（含 NAV / NCX / 无目录 / 重复 / 解析失败无残留 / 临时文件丢弃） | `cargo test` |
| 前端测试 | 10 passed | `pnpm test` |

补充：

- 解析器对 ZIP 条目数（10,000）、解压后总体积（2 GB）与单个 XML（8 MB）设上限。
- 导入上限 200 MB，仅接受 `.epub`。
- 文件先提交、数据库后写；数据库失败时删除文件或写入 `pending_cleanup`，避免数据库指向缺失文件。
- 封面暂不提取，`cover_path` 为空。

## 未验证项

- 文件选择对话框的实际点击、取消与多选（未自动化）。
- ≥ 50 MB 大文件、加密 EPUB、自定义字体。
- PDF / TXT / Markdown 导入。
- 导入取消与并发导入。
- 封面提取与封面展示。
- 生产打包模式（`tauri://localhost`）与 125% / 150% / 175% 缩放。

## 遗留问题

- 封面提取、PDF/TXT/MD 解析、阅读器接入。
- 任务取消接口 `task_cancel` 尚未实现。
- 导入事件目前只驱动书库页状态文本，任务中心 UI 未做。

## 产出

- [BACKEND.md](../../BACKEND.md) 导入编排说明
- [STORAGE.md](../../STORAGE.md) 两阶段文件提交与一致性
- [IPC_API.md](../../IPC_API.md) `books_import` 契约
- [DATABASE.md](../../DATABASE.md) S1-4 查询模式
- [DEPENDENCIES.md](../../DEPENDENCIES.md) `zip`、`quick-xml`、`tauri-plugin-dialog`

测试页面与 CDP 脚本位于临时 `build/m2-import/`，已清理，未入库。
