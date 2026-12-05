# M2.2 EPUB 阅读器 验证记录

- 版本：0.0.0（提交前）
- 日期：2026-12-05
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放
- 样本：`sample-alice.epub`（404.6 KB，readest 测试夹具）

## 目标

确认最小阅读链路在真实 Tauri 窗口中可用：从书库打开已导入 EPUB、通过 `asset` 协议加载、渲染正文、显示目录、翻页、保存阅读进度并在重新打开后恢复。

## 方法

1. 通过 `books_import` 导入样本，进入 `/read/<bookId>`。
2. 等待 epub.js 创建 iframe 并渲染内容。
3. 打开目录，点击 `Chapter 1 - Down the Rabbit Hole`，确认正文文本出现。
4. 点击「下一页」，等待防抖保存后读取 `reader_get_progress`。
5. 重新加载页面，确认恢复到保存位置且进度百分比保留。
6. 全程采集控制台错误与异常。

## 结果

| 检查项 | 结果 | 证据 |
|---|---|---|
| 阅读器打开 | 通过，1 个 epub.js iframe | `reader-result.json` |
| 书库入口 | 书库列表可进入 `/read/<id>` | 代码 + 截图 |
| 目录 | 14 项，包含 Title / About / Chapter 1–12 | `reader-result.json` |
| 正文渲染 | 通过，输出 Chapter 1 英文正文 | `reader-result.json`、`reader.png` |
| 翻页 | 通过，CFI 变化并保存到 `main0.xml` | `reader-result.json` |
| 进度百分比 | 4%（`0.0405405…`） | `reader-result.json` |
| 重新打开恢复 | 通过，恢复同一 CFI 与正文 | `reader-result.json` |
| 控制台错误 | 0 | `reader-result.json` |
| Rust 测试 | 45 passed（含进度仓储 upsert、服务校验、导入） | `cargo test` |
| 前端测试 | 13 passed（含目录扁平化、进度裁剪、schema） | `pnpm test` |

补充：

- epub.js locations 生成完成前百分比为 0；生成后通过 CFI 换算为全书百分比并重新上报，避免把已保存进度覆盖成 0。
- 阅读进度按书籍唯一存储，`locator_json` 保存 `{ type: 'epub', cfi, href }`，百分比范围 0–1。
- 保存采用 800 ms 防抖，离开页面时补一次最终保存。
- 阅读器只依赖 `ReaderAdapter`，epub.js 仅在 `EpubReaderAdapter` 中出现。

## 未验证项

- PDF / TXT / Markdown 阅读。
- 大文件（≥ 50 MB）的打开速度与 locations 生成耗时。
- 自定义字体、加密 EPUB、脚注跳转。
- 主题、字号、行距、分栏与夜间模式。
- 书签、高亮、摘录与批注。
- 125% / 150% / 175% 缩放与生产打包模式。
- 取消导入、并发打开同一本书。

## 遗留问题

- 大文件打开时 locations 生成可能延后百分比显示，需要后续做缓存或懒生成。
- 目录点击使用 epub.js href，尚未与数据库章节 ID 建立映射。
- 键盘翻页只支持左右方向键，未做快捷键配置。
- 阅读器尚无错误重试入口，只提供返回书库。

## 产出

- [READER.md](../../READER.md) 适配层与阅读进度说明
- [IPC_API.md](../../IPC_API.md) `books_get_files`、`reader_get_progress`、`reader_save_progress`
- [BACKEND.md](../../BACKEND.md) `ReaderService`
- [ROADMAP.md](../../ROADMAP.md) M2 进度

测试页面与 CDP 脚本位于临时 `build/m2-reader/`，已清理，未入库。
