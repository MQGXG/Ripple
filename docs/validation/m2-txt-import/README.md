# M2.3 TXT / Markdown 导入与阅读 验证记录

- 版本：0.0.0（提交前）
- 日期：2026-12-05
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放
- 样本：`C:\Users\GX\Desktop\龙族(江南).txt`（6.21 MB，UTF-8 无 BOM，2,207,513 字符，419 章）

## 背景

用户反馈该 TXT 无法导入。确认原因为导入只接受 `.epub`，返回 `BOOK_UNSUPPORTED_FORMAT`。本次补齐 TXT / Markdown 导入与文本阅读。

## 方法

1. 通过 `books_import` 导入用户提供的 6.21 MB TXT。
2. 校验书名、作者、文件格式、章节数。
3. 进入 `/read/<id>`，确认文本模式按章渲染。
4. 打开目录，切换到第 2 章。
5. 翻页滚动后读取 `reader_get_progress`。
6. 重新加载页面，确认恢复到保存章节与滚动位置。
7. 全程采集控制台错误。

## 结果

| 检查项 | 结果 | 证据 |
|---|---|---|
| TXT 导入 | 通过 | `txt-result.json` |
| 书名 / 作者 | `龙族` / `江南`（来自文本头部的 `书名：` / `作者：`） | `txt-result.json` |
| 文件格式 | `txt`，`text/plain; charset=utf-8`，6,512,367 字节 | `txt-result.json` |
| 章节切分 | 419 章，`第1章 献词`、`第2章 序幕：白帝城`… | `txt-result.json` |
| 文本渲染 | 通过，中文正文正常显示 | `txt-reader.png` |
| 目录 | 419 项，可跳转 | `txt-result.json` |
| 章节切换 | 第 1 章 → 第 2 章，标题与正文同步 | `txt-result.json` |
| 进度保存 | `{ type: 'text', chapter, offset }` | `txt-result.json` |
| 刷新恢复 | 恢复到第 2 章与保存的滚动位置 | `txt-result.json` |
| 控制台错误 | 0 | `txt-result.json` |
| Rust 测试 | 50 passed（含 TXT 元数据、章节、GB18030 回退、导入） | `cargo test` |
| 前端测试 | 17 passed（含文本标题识别、章节切分、进度计算） | `pnpm test` |

## 实现要点

- 导入按扩展名分派：EPUB 走 ZIP/OPF；TXT / Markdown 走文本解析。
- 文本先解码并统一转换为 UTF-8 再写入资料库；支持 UTF-8、UTF-8 BOM、UTF-16 BOM，无法按 UTF-8 解码时回退 GB18030。
- 去重使用归一化后的文本哈希，同一内容的不同编码视为重复。
- 从文本前 40 行提取 `书名：`、`作者：`、`简介：`，缺失时用文件名。
- 章节标题识别规则：`第N章/节/卷/回/部/篇`、`Chapter N`，且行长度 ≤ 80。
- 阅读器文本模式只渲染当前章节，避免一次性把 6 MB 文本塞进 DOM；目录与滚动进度独立保存。
- TXT / Markdown 上限 50 MB；Markdown 当前按纯文本显示，尚未渲染标题、列表等语法。

## 未验证项

- PDF 导入与阅读。
- Markdown 语法渲染（标题、列表、代码块、链接）。
- 超过 50 MB 的文本文件。
- 实际 GBK 文件的端到端导入（已有 GB18030 单元测试）。
- 125% / 150% / 175% 缩放与生产打包模式。

## 遗留问题

- Markdown 目前按纯文本阅读，后续接 Markdown 渲染。
- 后端章节只保存 `line:<行号>`，阅读器按相同规则重新切分；后续可统一为一份章节索引。
- 文本模式的页码感较弱，目前按章节 + 滚动比例显示进度。

## 产出

- [BACKEND.md](../../BACKEND.md) 文本导入说明
- [READER.md](../../READER.md) 文本阅读与 `text` 定位
- [IPC_API.md](../../IPC_API.md) `books_import` 支持格式
- [DEPENDENCIES.md](../../DEPENDENCIES.md) `encoding_rs`

测试页面与 CDP 脚本位于临时 `build/m2-txt/`，已清理，未入库。
