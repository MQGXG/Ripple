# 内容上色验证

- 版本：`0.0.0`（开发构建）
- 日期：2026-12-06
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 目标

参考 ColorTxt 的「内容上色」代码思路，在 Ripple 中实现同类能力：用户定义术语组 + 语义分类上色，TXT / EPUB / PDF 同时生效，并提供总开关与分类开关。

## 落地

- 数据：
  - `term_highlights` 保存用户术语组（本书 / 全局、8 色）。
  - `content_color_settings` 保存总开关与分类开关（引号、括号、标点、数字、字母、特殊标记）。
- 语义分类：
  - 引号内文字：`“”`、`‘’`、`「」`、`『』`、`""`。
  - 括号内文字：`（）`、`()`、`【】`、`[]`、`《》`、`〈〉`、`{}`。
  - 标点：中英文标点与引号 / 括号分隔符。
  - 数字、拉丁字母、特殊标记（※ ★ ☆ ◆ ◇ ● ○ ■ □ ▲ △ # @）。
- 优先级：
  - 自定义术语优先于语义分类；
  - 标点 / 数字 / 字母 / 特殊标记优先于引号、括号内文字；
  - 引号和括号只填充剩余未占用的文字，避免覆盖术语与数字。
- 渲染：
  - 使用 CSS Custom Highlight API，不改动正文 DOM、CFI 或选区偏移。
  - TXT / Markdown 作用于正文容器；EPUB 注入 iframe 并在每次 `rendered` 后重应用；PDF 作用于当前页文本层。
  - 分类颜色映射到 8 个语义 token，浅色 / 深色 / 皮肤共用。
- 交互：
  - 阅读器顶栏新增「上色」按钮，一键开关，开启时高亮。
  - 阅读侧栏新增「高亮词」页签：总开关、搜索、新建、分组列表、编辑与删除。
  - 点击分组定位到正文首个匹配词；单独「编辑」按钮打开编辑对话框。
  - 编辑对话框使用共享 10 色调色板改色，支持收藏到全局与按词拆分。
  - 侧栏支持导入 / 导出 JSON、合并同色同作用域分组。
  - More 菜单「内容上色」打开完整面板，包含总开关、6 个分类开关、分类颜色自定义与术语组管理。
  - 选区浮条「上色」把选中文字带入新建对话框。
  - 设置持久化，刷新后保留。
- 跨文本节点：
  - 引号 / 括号匹配会跨过同一阅读面内的多个文本节点，能处理样式拆分后的引号；
  - 单个跨节点范围限制 500 字符，避免未闭合引号造成大段误上色。

## 验证结果

| 检查项             | 结果                                             | 证据                                    |
| ------------------ | ------------------------------------------------ | --------------------------------------- |
| 语义分类上色       | 引号、括号、标点、数字、字母、标记均按分类上色   | `content-color-rich.png`、`result.json` |
| 自定义术语优先     | 路明非 azure 覆盖引号内 cinnabar                 | `content-color-rich.png`、`result.json` |
| 总开关             | 顶栏「上色」关闭后 `CSS.highlights` 清空         | `content-color-off.png`、`result.json`  |
| 分类开关           | 关闭标点后 teal 高亮消失，重新开启恢复           | `result.json`                           |
| 设置面板           | 总开关 + 6 个分类开关 + 术语组管理               | `content-color-panel.png`               |
| 侧栏高亮词         | 目录 / 书签 / 标注 / 摘录 / 高亮词五个页签       | `term-sidebar.png`                      |
| 编辑高亮词         | 10 色调色板、术语输入与作用范围                  | `term-edit-dialog.png`                  |
| 调色板改色         | 由 azure 改为 rose，正文与列表颜色同步           | `term-sidebar-rose.png`、`result.json`  |
| 分类颜色自定义     | 标点由 teal 改为 rose，正文标点同步              | `category-colors.png`、`result.json`    |
| 侧栏点击定位       | 点击「路明非」后选中正文中的「路明非」           | `result.json`                           |
| 合并同色           | 两个 azure 分组合并为「路明非、楚子航」          | `merge-split.png`、`result.json`        |
| 按词拆分           | 合并组拆分为两个单词组                           | `merge-split.png`、`result.json`        |
| 导入 / 导出        | 导出 2 组，清空后导入 2 组                       | `result.json`                           |
| 跨文本节点引号     | `<span>“你</span><span>好”</span>` 匹配为「你好」 | `pnpm test`                             |
| 刷新持久化         | 刷新后总开关与分类设置恢复，颜色重新应用         | `result.json`                           |
| TXT 上色           | 路明非 cinnabar、门 jade，本书优先于全局 azure   | `term-txt.png`、`result.json`           |
| PDF 上色           | Ripple amber、PDF teal                           | `term-pdf.png`、`result.json`           |
| EPUB 上色          | 路明非 azure、卡塞尔学院 jade                    | `term-epub.png`、`result.json`          |
| 管理面板           | 分别展示本书 / 全局分组，颜色显示中文名          | `term-panel.png`                        |
| 面板新建分组       | 新增「楚子航」分组成功                           | `result.json`                           |
| Rust 测试          | 104 passed                                       | `cargo test`                            |
| 前端测试           | 44 passed                                        | `pnpm test`                             |
| `clippy` / `fmt`   | 通过                                             | 命令输出                                |
| `typecheck` / `lint` / `build` | 通过                                | 命令输出                                |
| `check:theme`      | 通过                                             | 命令输出                                |

## 截图

- `content-color-rich.png`：TXT 正文的引号、括号、标点、数字、字母、标记与自定义术语同时上色。
- `content-color-panel.png`：总开关、6 个分类开关与自定义术语组。
- `content-color-off.png`：顶栏「上色」关闭后的纯正文。
- `term-sidebar.png`：阅读侧栏「高亮词」页签与分组列表。
- `term-edit-dialog.png`：编辑高亮词对话框与 10 色调色板。
- `term-sidebar-rose.png`：使用调色板改为玫红后的列表与正文。
- `category-colors.png`：分类颜色自定义，标点改为玫红。
- `merge-split.png`：合并同色与按词拆分后的分组列表。
- `term-txt.png`：TXT 自定义术语（路明非 / 门）。
- `term-pdf.png`：PDF 文本层术语上色。
- `term-epub.png`：EPUB iframe 内术语上色。
- `term-panel.png`：自定义术语管理面板。

## 已知边界

- 自定义术语按字面量、忽略大小写匹配；不做正则、词边界或繁简转换。
- 引号 / 括号按单个文本节点配对；跨段落的未闭合引号不跨节点匹配。
- 引号 / 括号内文字优先让位于术语、数字、字母、标点，因此同一段文字只显示一种颜色。
- 每个渲染面最多 2,000 个 Range / 色，超出部分不绘制。
- 上色不参与搜索、摘录或导出。
- EPUB 字数与阅读速度仍不参与估算。

## 验证后清理

- 验证创建的术语组与测试 TXT / PDF / EPUB 书籍已删除，`term_highlights` 为空。
- `content_color_settings` 恢复为默认：总开关关闭、分类开启。
- 阅读会话已清空，资料库仍保留《龙族》。
- 阅读进度已恢复为第 2 章 offset 1132。
- 外观恢复为验证前的 `light / mountains`。
- 临时脚本与截图在 `build/color-verify/`、`build/term-verify/`，验证后删除。
- `tauri.conf.json` 的临时远程调试参数在验证后移除。
