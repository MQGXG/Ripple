# M3.1 EPUB 高亮与批注 验证记录

- 版本：0.0.0（提交前）
- 日期：2026-12-05
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放
- 样本：`sample-alice.epub`（404.6 KB，readest 测试夹具）

## 目标

完成 M3 的第一块：EPUB 选区高亮、批注创建、刷新后恢复、删除，并保证高亮定位使用 CFI。

## 方法

1. 导入 EPUB，打开第 1 章。
2. 在 iframe 内程序化选中一段文字，触发 epub.js `selected` 事件。
3. 点击黄色高亮，调用 `highlights_create`，检查返回的 CFI range 与选中文本。
4. 打开「高亮」面板，为高亮添加批注并保存。
5. 重新加载页面，确认高亮、批注与高亮渲染仍在。
6. 删除批注，再删除高亮，确认数据库与列表同步清空。
7. 全程采集控制台错误。

## 结果

| 检查项 | 结果 | 证据 |
|---|---|---|
| 选区识别 | 选中 `Alice was beginning to g` | `highlights-result.json` |
| 创建高亮 | 通过，颜色 `yellow`，CFI range | `highlights-result.json` |
| 高亮渲染 | 正文出现黄色背景 | `highlights.png` |
| 创建批注 | 通过，内容 `这是一条测试批注` | `highlights-result.json` |
| 刷新恢复 | 高亮与批注仍在，正文仍高亮 | `highlights-result.json` |
| 删除批注 | 通过，annotations 为空 | `highlights-result.json` |
| 删除高亮 | 通过，highlights 为空 | `highlights-result.json` |
| 控制台错误 | 0 | `highlights-result.json` |
| Rust 测试 | 66 passed | `cargo test` |
| 前端测试 | 21 passed | `pnpm test` |

## 实现要点

- `highlights` 保存 `locator_json`（CFI range）、`selected_text`、颜色；`annotations` 通过 `highlight_id` 关联。
- 颜色白名单：`yellow`、`green`、`blue`、`pink`；epub.js 以 SVG `fill` 渲染。
- 删除高亮时在同一事务内软删除其批注。
- 高亮面板按创建时间列出，可点击定位、改色、写批注、删除。
- 选区工具条在正文底部浮出，选择颜色后立即保存并清除选区。
- 高亮只在 EPUB 模式启用；PDF / 文本暂不支持。

## 未验证项

- PDF 与 TXT 的高亮（需要文本层/字符偏移定位）。
- 高亮跨章节、跨页的选区。
- 大量高亮（数百条）的面板性能与重叠高亮。
- 高亮颜色修改的端到端 UI 操作（接口与按钮已实现，本次未点击验证）。
- 批注多条的排序与编辑体验。
- 125% / 150% / 175% 缩放与生产打包模式。

## 遗留问题

- 高亮尚未进入摘录流程，M3.2 将把高亮/批注转为摘录。
- 高亮选择文本的编辑（只支持改颜色与删除）。
- PDF / 文本高亮需要先启用文本层与字符偏移。
- 高亮列表未在书库或全局入口展示。

## 产出

- [READER.md](../../READER.md) 高亮与批注
- [BACKEND.md](../../BACKEND.md) `AnnotationService`
- [IPC_API.md](../../IPC_API.md) 高亮与批注命令

测试页面与 CDP 脚本位于临时 `build/m3-highlights/`，已清理，未入库。
