# S1-1 EPUB 引擎选型 spike

- 状态：已完成（功能验证）／Tauri 集成待 M2 复验
- 日期：2026-12-05
- 环境：Windows 11 / Chromium 系浏览器（Edge，headless）/ 1280×800 / 100% 缩放
- 时间盒：1 个工作日

## 结论摘要

在 9 本真实样本上，**epub.js 与 foliate-js 的渲染、目录、CFI 定位、翻页、选区提取全部通过**，没有出现失败类别。按 [SPIKES.md](../../SPIKES.md) 的决策线（问题超过 3 类才评估替代），**V1 采用 epub.js**，并用 `ReaderAdapter` 隔离；foliate-js 作为明确的回退方案，回退触发条件写在 [ADR 0006](../../ADR/0006-epub-engine.md)。

> 本次未覆盖 Tauri `asset://` 协议、50 MB 大文件、加密字体和脚注交互跳转，这些作为 M2 集成前的复验门禁，见文末「遗留验证」。

## 候选与许可证

许可证以实际仓库 / npm 元数据核实为准，均已登记 [DEPENDENCIES.md](../../DEPENDENCIES.md)。

| 候选 | 许可证 | 维护状态（核实日期 2026-12-05） |
|---|---|---|
| epub.js 0.3.93 | BSD-2-Clause | 最近提交 2026-03-24，发布节奏慢 |
| foliate-js（上游原仓库） | MIT | 最近提交 2026-05-01，提交较零散 |
| Readium Web Toolkit | BSD-3-Clause | `@readium/navigator` 2.18.0，2026-12-04 更新，最活跃 |

foliate-js 传递依赖：`@zip.js/zip.js`（BSD-3-Clause）、`fflate`（MIT）；仅 PDF 分支用 `pdfjs-dist`（Apache-2.0）。全部允许闭源商用。

> readest 使用 foliate-js 的 fork，而 readest 本体为 AGPL。本 spike **只使用 foliate-js 上游 MIT 源码**，未参考 readest 任何代码。

## 样本

样本取自 readest 的公开测试夹具，均为小体积、结构已知的回归样本；大文件与真实中文长篇未纳入本次。

| # | 样本 | 体积 | 覆盖点 |
|---|---|---|---|
| 1 | `sample-alice.epub` | 404.6 KB | 英文小说、封面、16 spine、14 目录项 |
| 2 | `sample-vertical-rl.epub` | 3.2 KB | 日文竖排（vertical-rl） |
| 3 | `repro-6155-footnote-images.epub` | 24.4 KB | 中文长文 + 脚注图片（约 87 万字符） |
| 4 | `repro-6128-image-highlight.epub` | 7.1 KB | 图片高亮定位 |
| 5 | `sample-table-layout.epub` | 3.1 MB | 中文竖排标题 + 复杂表格，12 spine |
| 6 | `repro-6129-tall-table.epub` | 2.9 KB | 超高表格分页 |
| 7 | `repro-6221-image-column-spill.epub` | 2.9 KB | 图片跨栏溢出 |
| 8 | `repro-duokan-cover-percent.epub` | 2.2 KB | 百分比尺寸的全屏封面 |
| 9 | `sample-table-wide.epub` | 2.2 KB | 超宽表格 |

## 验证方法

- 在 `build/s1-1-epub-engines/harness/`（已被 gitignore）用 Vite 起临时页，`playwright-core` 驱动本机 Edge。
- 每个样本执行：打开 → 取 metadata/TOC/spine → 渲染首页 → 记录 CFI → 翻页并比较 CFI → 在正文首段构造 Range 并读取选区文本。
- 分别验证两种来源：HTTP URL 与 `ArrayBuffer/File`（对应 Tauri 下 IPC 取字节的方式）。
- 原始结果：`results.json`、`results-buffer.json`（工作区临时产物，未入库）。

## 结果

### 功能结果（URL 来源，9 本）

| 维度 | epub.js | foliate-js | 说明 |
|---|---|---|---|
| 渲染成功率 | 9/9 | 9/9 | 封面页 `innerText=0` 属正常，非失败 |
| 目录 | 9/9 | 9/9 | 目录数量与样本一致 |
| CFI 获取 | 9/9 | 9/9 | 均可取得稳定 CFI |
| 翻页 | 9/9 移动 | 9/9 移动 | CFI 均发生变化 |
| 选区提取 | 有文本页全通过 | 有文本页全通过 | 纯图片页为 0，符合预期 |
| 控制台错误 | 0 | 0（URL 来源） | — |
| 打开耗时 | 1.1–2.5 s | 1.1–1.9 s | 最大样本 3.1 MB |

### 功能结果（ArrayBuffer/File 来源，4 本）

| 维度 | epub.js | foliate-js | 说明 |
|---|---|---|---|
| 打开成功 | 4/4 | 4/4 | `ePub(arrayBuffer)` / `view.open(File)` |
| 渲染 / 目录 / CFI / 翻页 / 选区 | 4/4 | 4/4 | 与 URL 来源一致 |
| 控制台错误 | 0 | `sample-alice` 有 1 个非致命错误 | overlayer 解构 `el.style` 报错，渲染仍正常 |

### 未通过 / 未验证

| 维度 | 状态 |
|---|---|
| 脚注交互跳转并返回 | 未验证（只确认脚注内容可渲染） |
| 加密 / 混淆字体 | 未验证 |
| NCX 与 nav 并存的多级目录 | 未验证（样本目录层级较浅） |
| 50 MB 大文件首次打开 < 5 s | 未验证（最大样本 3.1 MB） |
| Tauri `asset://` 受控协议加载 | 未验证（本次走 HTTP 与内存字节） |
| 自定义字体加载 | 未验证 |
| 竖排中文断行与标点 | 仅日文竖排样本通过，中文竖排未单测 |

## 结论

- **采用**：epub.js 作为 V1 EPUB 引擎，包在 `ReaderAdapter` 后面。
- **依据**：已测维度零失败，符合既有依赖决策与「最小改动」原则；API 资料多，适合单人维护。
- **保留**：foliate-js 作为回退方案。若 M2 集成阶段下列任一类失败达到 3 类，切换 foliate-js：
  1. 脚注跳转 / 返回不可用或错位；
  2. 加密字体或自定义字体报错；
  3. 大文件打开超时或翻页卡顿；
  4. Tauri 受控协议下资源（图片/CSS/字体）加载失败。
- **已知缺陷**：
  - epub.js 维护节奏慢，0.3.x 长期未大版本更新；
  - 复杂表格 / 跨栏图片可能需要局部补丁；
  - foliate-js 的 overlayer 在个别样本有非致命报错，若切换需先修。
- **遗留问题**：见下节复验清单。

## 遗留验证（M2 集成门禁）

在接入真实阅读器前后补做，结果回填本文件：

1. 用 Tauri 自定义协议（refer [SPIKES.md](../../SPIKES.md) S1-3）加载托管 EPUB，确认图片 / CSS / 字体子资源可用，且不暴露绝对路径。
2. 50 MB 以上真实中文书，测首次打开、翻页、TOC 跳转。
3. 加密 / 混淆字体样本。
4. 脚注点击跳转并返回原位置。
5. 自定义字体与字号 / 行距 / 主题切换。
6. 100% / 125% / 150% / 175% 缩放下分页与选区。

## 产出

- [ADR 0006：EPUB 引擎选型](../../ADR/0006-epub-engine.md)
- [DEPENDENCIES.md](../../DEPENDENCIES.md) 5.1 更新
- [READER.md](../../READER.md) 引擎与适配层说明

## 证据

| 检查项 | 结果 | 证据 |
|---|---|---|
| epub.js 日文竖排 | 通过 | `epubjs-sample-vertical-rl.png` |
| foliate-js 日文竖排 | 通过 | `foliate-sample-vertical-rl.png` |
| epub.js 中文长文 + 脚注图片 | 通过 | `epubjs-repro-6155-footnote-images.png` |
| foliate-js 英文小说封面与分页 | 通过 | `foliate-sample-alice.png` |

原始批量结果 `results.json`、`results-buffer.json` 与完整截图包为临时产物，已随 `build/s1-1-epub-engines/` 清理，未入库。
