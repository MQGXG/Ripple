# 内容上色验证

- 版本：`0.0.0`（开发构建）
- 日期：2026-12-06
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 目标

验证 ColorTxt 式「内容上色」在 Ripple 中的落地：用户定义术语组与颜色，TXT / EPUB / PDF 三种阅读面同时上色，本书分组优先于全局分组。

## 落地

- 数据：新增 migration `0003_term_highlights.sql`，创建 `term_highlights`。
  - `book_id` 为空表示全局，否则只作用于对应书籍。
  - `color` 只保存颜色键，不保存色值；`terms_json` 保存去重后的术语数组。
- 后端：
  - `term_highlights_list` / `create` / `update` / `delete`。
  - 每组最多 30 个术语，单个术语 ≤ 50 字符，每组作用域最多 100 个分组。
  - 8 个颜色键：cinnabar、amber、olive、jade、teal、azure、indigo、plum。
- 前端：
  - 阅读器 More 菜单新增「内容上色」；选区浮条新增「上色」，把选中文字带入新建表单。
  - 面板支持本书 / 全局作用域、8 色选择、编辑与删除。
  - 颜色映射到 `tokens.css` 的 8 个语义 token，浅色 / 深色 / 皮肤共用。
- 渲染：
  - 使用 CSS Custom Highlight API，不改动正文 DOM、CFI 或选区偏移。
  - TXT / Markdown 作用于正文容器；EPUB 注入 iframe 并在每次 `rendered` 后重应用；PDF 作用于当前页文本层。
  - 同一术语以本书分组优先；不支持 Highlight API 时静默降级。

## 验证结果

| 检查项           | 结果                                                   | 证据                            |
| ---------------- | ------------------------------------------------------ | ------------------------------- |
| TXT 上色         | 路明非 cinnabar、门 jade，本书优先于全局 azure         | `term-txt.png`、`result.json`   |
| PDF 上色         | Ripple amber、PDF teal                                 | `term-pdf.png`、`result.json`   |
| EPUB 上色        | 路明非 azure、卡塞尔学院 jade                          | `term-epub.png`、`result.json`  |
| 管理面板         | 分别展示本书 / 全局分组，颜色显示中文名                | `term-panel.png`                |
| 面板新建分组     | 新增「楚子航」分组成功                                 | `result.json`                   |
| 颜色与范围       | 8 色可选，本书 / 全局切换                              | `term-panel.png`                |
| Rust 测试        | 101 passed                                             | `cargo test`                    |
| 前端测试         | 42 passed                                              | `pnpm test`                     |
| `clippy` / `fmt` | 通过                                                   | 命令输出                        |
| `typecheck` / `lint` / `build` | 通过                                    | 命令输出                        |
| `check:theme`    | 通过                                                   | 命令输出                        |

## 截图

- `term-txt.png`：TXT 正文的路明非与「门」上色。
- `term-pdf.png`：PDF 文本层的 Ripple 与 PDF 上色。
- `term-epub.png`：EPUB iframe 内的路明非与卡塞尔学院上色。
- `term-panel.png`：内容上色面板，本书与全局分组、中文颜色名。

## 已知边界

- 不自动判断词性或角色，不做自动 9 色语义上色；术语由用户维护。
- 上色只改变文字颜色，不支持底色、下划线、波浪线或导出到剪贴板。
- 术语按字面量、忽略大小写匹配；不做正则、词边界或繁简转换。
- 每个渲染面最多 2,000 个 Range / 色，超出部分不绘制。
- 上色依赖 WebView2 的 CSS Custom Highlight API；不支持时静默降级。
- 上色不参与搜索、摘录或导出。

## 验证后清理

- 验证创建的 6 个分组与面板新增分组已全部删除，`term_highlights` 为空。
- 测试 EPUB / PDF 书籍已删除，资料库仍保留《龙族》。
- 阅读进度已恢复为验证前的第 2 章 offset 1132；验证产生的阅读会话已清空。
- 外观保持验证前的 `light / mountains`。
- 临时 EPUB / PDF 生成脚本、CDP 脚本与截图在 `build/term-verify/`，验证后删除。
- `tauri.conf.json` 的临时远程调试参数在验证后移除。
