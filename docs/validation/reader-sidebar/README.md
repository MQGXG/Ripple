# 阅读侧栏与选区浮条验证

- 版本：`0.0.0`（开发构建）
- 日期：2026-12-05
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 目标

把原来的目录 / 书签 / 高亮三个互斥浮层合并成同一个阅读侧栏，并把选中文字后的固定底栏改成贴着选区的浮条。

## 落地

- 新增 `ReaderSidebar.vue`：
  - 目录 / 书签 / 标注三个页签；
  - 面板头、空状态、底部计数；
  - 当前章节高亮、自动居中、定位当前章节；
  - 标注按章节分组，卡片显示颜色、摘录、批注；
  - 书签添加、跳转、删除。
- 新增 `ReaderSelectionToolbar.vue`：
  - 贴合选区，空间不足自动向下；
  - 复制、四色选择、高亮、批注、取消；
  - 颜色选择与高亮动作分开，避免误触即写库。
- `EpubReaderAdapter` 的选区增加屏幕矩形，浮条使用视口坐标定位。
- 新建高亮时把当前章节 href 写入 locator，侧栏可以按章节分组。
- 撤销原来的三个 `<aside>`，顶栏改为一个「侧栏」入口。

## 验证结果

| 检查项                       | 结果                                      | 证据                     |
| ---------------------------- | ----------------------------------------- | ------------------------ |
| 侧栏宽度                     | `320px`                                   | `result.json`            |
| 页签                         | 目录 / 书签 / 标注                        | `sidebar-toc.png`        |
| 章节跳转                     | 当前项 `Chapter 1 - Down the Rabbit Hole` | `result.json`            |
| EPUB 选区                    | `Alice was beginning to g`                | `result.json`            |
| 选区浮条位置                 | `left 211 / top 222`，位于选区上方        | `selection-toolbar.png`  |
| 选区浮条动作                 | 复制 / 四色 / 高亮 / 批注 / 取消          | `result.json`            |
| 批注写入                     | 侧栏标注页签与卡片同步                    | `sidebar-highlights.png` |
| 标注计数                     | `共 1 条标注`                             | `result.json`            |
| 书签                         | 添加当前位置并显示 `共 1 条书签`          | `sidebar-bookmarks.png`  |
| 控制台错误                   | 0                                         | `result.json`            |
| 前端测试                     | 29 passed                                 | `pnpm test`              |
| `pnpm build` / `check:theme` | 通过                                      | 命令输出                 |

## 截图

- `sidebar-toc.png`：目录页签、当前章节、底部计数与定位按钮。
- `selection-toolbar.png`：EPUB 选区浮条。
- `sidebar-highlights.png`：按章节分组的标注卡片与批注编辑。
- `sidebar-bookmarks.png`：书签页签与添加当前位置。

## 已知边界

- 选区浮条目前只接入 EPUB；TXT / PDF 的选区与文本定位后续做。
- 侧栏当前是浮层，不推挤正文，也没有固定宽度拖动；后续可以补 pin / resize。
- 摘录与知微页面尚未接入，当前浮条动作是复制 / 高亮 / 批注。
- 侧栏没有搜索页签、导出和批量操作。
- 书签和标注还没有重命名、排序。

## 验证后清理

- 临时 CDP 脚本与截图在 `build/reader-p1/`，验证后删除。
- 本机导入的测试书籍与资料库文件在验证后清理。
- `tauri.conf.json` 的临时远程调试参数在验证后移除。
