# 阅读笔记（锚定原文）验证

- 版本：`0.0.0`（开发构建）
- 日期：2026-12-06
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 目标

参考 ColorTxt 的「笔记」模块，在阅读器中实现锚定原文的阅读笔记：选区浮层写笔记、侧栏按章节分组、点击回到原文、编辑与删除。

## 落地

- 数据：新增 migration `0008_reader_notes.sql`，创建 `reader_notes`。
  - `book_id`、`locator_json`、`quote`、`content`、`created_at`、`updated_at`、`deleted_at`。
  - 与知微独立笔记分开，阅读笔记必须锚定到书籍原文位置。
- 后端：
  - `reader_notes_list` / `create` / `update` / `delete`。
  - 校验书籍存在、定位 JSON、引用文字与内容长度；删除为软删除。
- 阅读器：
  - 选区浮条新增「笔记」，打开浮动笔记框；显示引用文字、正文输入、取消 / 确定。
  - `Ctrl / Cmd + Enter` 保存，`Esc` 取消。
  - 侧栏新增「笔记」页签，按章节 / 页码分组，显示引用与笔记正文。
  - 点击笔记回到原文定位；支持编辑与删除。
  - 新建后自动打开侧栏笔记页签。
- 支持格式：TXT / Markdown、EPUB、PDF，定位复用现有 `ReaderLocator`。

## 验证结果

| 检查项       | 结果                                         | 证据                              |
| ------------ | -------------------------------------------- | --------------------------------- |
| 选区写笔记   | 选中「路明非」后浮层打开，保存成功           | `note-composer.png`、`result.json` |
| 侧栏分组     | 笔记显示在「第一章 测试」下                   | `notes-sidebar.png`、`result.json` |
| 引用与正文   | 显示引用「路明非」与笔记正文                 | `notes-sidebar.png`               |
| 点击回原文   | 笔记定位复用阅读 Locator                     | `result.json`                     |
| 编辑笔记     | 内容由「这是我的阅读笔记」改为「修改后的笔记」 | `result.json`                     |
| 删除笔记     | 删除后列表为空                               | `result.json`                     |
| Rust 测试    | 106 passed                                   | `cargo test`                      |
| 前端测试     | 45 passed                                    | `pnpm test`                       |
| `clippy` / `fmt` | 通过                                     | 命令输出                          |
| `typecheck` / `lint` / `build` | 通过                        | 命令输出                          |
| `check:theme` | 通过                                        | 命令输出                          |

## 截图

- `note-composer.png`：选区「路明非」后的浮动笔记框。
- `notes-sidebar.png`：侧栏「笔记」页签，按章节分组显示引用与正文。

## 已知边界

- 阅读笔记与知微独立笔记是两套数据：阅读笔记必须关联书籍与定位。
- 笔记定位依赖现有 Locator；书籍删除后阅读笔记随书籍不可见。
- 暂未加入笔记导出 / 导入、清除失效笔记。
- 侧栏笔记列表暂不支持全文搜索。
- 笔记排序为创建时间正序，与原文顺序一致。

## 验证后清理

- 验证创建的阅读笔记已删除，`reader_notes` 为空。
- 测试 TXT 书籍已删除，资料库仍保留《龙族》。
- 阅读会话已清空。
- 临时脚本与截图在 `build/notes-verify/`，验证后删除。
- `tauri.conf.json` 的临时远程调试参数在验证后移除。
