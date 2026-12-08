# 写作列表交互与统一导入导出设计

- 日期：2026-12-08
- 状态：设计稿，P1–P3、P4a / P4b、DOCX 导入与追加续写已实施，导出管线 P4–P6 待实施。
- 范围：Windows 桌面（Tauri 2）
- 相关文档：[WRITER.md](../WRITER.md)、[FRONTEND.md](../FRONTEND.md)、[IPC_API.md](../IPC_API.md)、[DATABASE.md](../DATABASE.md)、[DEPENDENCIES.md](../DEPENDENCIES.md)

## 1. 背景与目标

本轮要解决四类问题：

1. 章节列表缺少右键菜单，不能直接导出单章。
2. 列表拖拽排序目前内联在章节侧栏，其他列表无法复用。
3. 章节目录单次只加载 200 条，长作品会被静默截断，导出达到 500 章直接拒绝。
4. 写作与书库的导入导出没有共享格式层；书库目前只有导入，没有导出；项目尚未支持 DOCX。

目标：

- 章节右键菜单与单章导出可用，且菜单组件可复用。
- 抽出通用拖拽排序，每个列表独立作用域、互不干扰。
- 1000 章以上目录可加载、可搜索、可排序、可导出。
- 书库与写作共用一套导出中间模型和格式渲染器。
- 为 DOCX / EPUB / PDF 定义清楚的分期与选型，不在未验证时承诺保真度。

## 2. 现状核对

以当前代码为准：

- 章节侧栏只有单击打开、回收站恢复 / 彻底删除；没有右键菜单。
- 作品卡片、作品分组卡片各自内联实现右键菜单，没有共享 `ContextMenu`。
- 单章导出不存在；只有整部作品导出：
  - 单文件 Markdown；
  - 分章 `.md` 文件夹。
- 书库只有导入（EPUB / PDF / TXT / MD），没有导出。
- DOCX 在前后端均未接入。
- 章节排序刚完成 P0：`documents.sort_order` + 侧栏拖拽；拖拽逻辑内联在 `WriterSidebar.vue`。
- 章节列表前端固定 `limit: 200`；后端默认 200、上限 500；`workExport` 达到 500 章直接报错。
- 写作导入支持 `.md` / `.markdown` / `.txt`；书库导入由 Rust 处理 EPUB / PDF / TXT / MD。

## 3. 范围与非目标

### 3.1 本期设计范围

- 共享 `ContextMenu`、章节右键菜单、单章导出 TXT / MD。
- 通用 `useDragSort`，替换章节、文件夹、作品排序中的内联拖拽。
- 轻量目录接口、虚拟列表、目录过滤、分批导出。
- 共享 `ExportDocument` 中间模型与 `ExportSource` / `ExportRenderer` 分层。
- 写作整本导出与书库整本导出共用 Rust 渲染器。
- TXT / MD 先落地；EPUB / PDF 定义实现方案；DOCX 定义接口与选型 spike。

### 3.2 非目标

- 分屏编辑。
- OCR；扫描版 PDF 的正文转换后续再评估。
- 跨列表拖拽移动章节（例如把章节拖进另一个文件夹）。
- DRM 解密；只导出用户已导入且有权使用的内容。
- Web 版。
- 云同步。
- 带批注 / 高亮的“阅读笔记导出”。

## 4. 总体方案

采用 **Rust 统一导出管线**：

```text
来源适配器                 中间模型                 格式渲染器
写作 TipTap JSON  ─┐                          ┌─ TXT
书库 EPUB        ─┼─> ExportDocument ─────────┼─ MD
书库 PDF         ─┤   （章节 / 块 / 行内样式） ├─ DOCX
书库 TXT / MD    ─┘                          ├─ EPUB
                                             └─ PDF
```

原则：

- 来源与格式解耦，避免“来源数 × 格式数”的链路爆炸。
- `ExportDocument` 放 domain，来源解析与编排放 application，格式渲染与文件写入放 infrastructure。
- Tauri command 只做参数校验、DTO 转换、错误映射，不写格式分支。
- 重依赖（DOCX / PDF / EPUB）放在 adapter 后面，按格式 feature flag 控制。
- 先实现 TXT / MD 验证中间模型，再上 EPUB / PDF / DOCX。

### 4.1 为什么不把格式逻辑放前端

- 书库 EPUB / PDF 解析已经在 Rust，前端渲染会形成两条链路。
- 文件写入、图片嵌入、字体嵌入、临时文件清理都更适合 Rust。
- 同一套渲染器可被写作与书库复用，测试也更集中。

前端保留的职责：

- 导出对话框、格式选择、路径选择、进度与错误提示。
- 写作侧把 TipTap JSON 交给后端；不在前端生成 DOCX / EPUB / PDF。

## 5. 共享中间模型

### 5.1 `ExportDocument`

```rust
pub struct ExportDocument {
    pub schema_version: u32,
    pub title: String,
    pub author: Option<String>,
    pub description: Option<String>,
    pub chapters: Vec<ExportChapter>,
}

pub struct ExportChapter {
    pub title: String,
    pub blocks: Vec<ExportBlock>,
}

pub enum ExportBlock {
    Paragraph(Vec<ExportRun>),
    Heading { level: u8, runs: Vec<ExportRun> },
    Quote(Vec<ExportBlock>),
    List { ordered: bool, items: Vec<Vec<ExportBlock>> },
    Image { asset: ExportAsset, alt: String },
    Rule,
}

pub struct ExportRun {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub code: bool,
}

pub struct ExportAsset {
    pub relative_path: String,
    pub mime_type: Option<String>,
}
```

约束：

- `schema_version` 从 1 开始；新增字段必须兼容旧渲染器，破坏性变更提升版本。
- 中间模型只表达业务内容，不包含主题、字体、稿纸、UI 排版。
- 图片只保存资料库相对路径；渲染时由资源解析器读取并嵌入或复制。
- 图片缺失时跳过该图片并记录 warning，不因单张图片失败中断整本导出。
- TipTap 未知节点降级为文本或 warning，不静默丢内容。
- 渲染器不得反向依赖写作或书库的具体表结构。

### 5.2 来源适配器

```rust
pub trait ExportSource {
    fn load(&self, selection: &ExportSelection) -> Result<ExportDocument, AppError>;
}
```

来源：

- `WriterWorkSource`：作品 + 章节 + TipTap JSON。
- `WriterChapterSource`：单章导出。
- `LibraryBookSource`：书库 EPUB / PDF / TXT / MD。

### 5.3 格式渲染器

```rust
pub trait ExportRenderer {
    fn format(&self) -> ExportFormat;
    fn render(
        &self,
        document: &ExportDocument,
        assets: &dyn ExportAssetResolver,
    ) -> Result<Vec<u8>, AppError>;
}
```

格式注册表按 `ExportFormat` 分发，禁止在 command 或来源适配器里写 `match format` 的业务分支。

## 6. 右键菜单与单章导出

### 6.1 共享 `ContextMenu`

新增 `src/components/ui/ContextMenu.vue` 与 `src/composables/useContextMenu.ts`。

组件职责：

- Teleport 到 `body`，`position: fixed`。
- 根据点击位置与视口边界自动翻转，避免溢出。
- 点击外部、Esc、滚动、窗口失焦时关闭。
- `role="menu"`、`role="menuitem"`、方向键移动焦点、Enter 触发。
- 危险项使用 `text-danger`，但颜色只取语义 token。

API 草案：

```ts
interface ContextMenuItem {
  id: string
  label: string
  danger?: boolean
  disabled?: boolean
  shortcut?: string
}
```

```ts
const menu = useContextMenu()
menu.openAt(event, items)
menu.close()
```

现有 `WriterWorkCard.vue`、`WriterWorkGroupCard.vue` 的内联菜单迁移到共享组件，行为保持不变。

### 6.2 章节右键菜单

首期菜单项：

- 打开
- 导出章节
- 重命名
- 删除章节（危险项）

分屏编辑只记录为后续入口，不显示不可用菜单项。

### 6.3 单章导出

新增 `ChapterExportDialog.vue`：

- 格式：TXT、MD；DOCX 实现后再出现，不显示不可用选项。
- 文件名默认使用清理后的章节标题。
- 通过系统保存对话框选择路径。
- 导出中禁用确认按钮，失败显示明确错误。

命令草案：

```text
documents_export_chapter
入参：{ input: { documentId, path, format: 'txt' | 'md' | 'docx' } }
返回：{ path, bytes, format }
```

单章导出只导出当前章节正文，不包含作品头、其他章节或目录。

## 7. 通用拖拽排序

### 7.1 `useDragSort`

```ts
interface DragSortOptions<T> {
  items: Ref<T[]>
  getId: (item: T) => string
  scope: string
  canDrag?: (item: T) => boolean
  onReorder: (orderedIds: string[], scope: string) => void | Promise<void>
}
```

返回：

```ts
{
  draggingId,
  overId,
  onDragStart,
  onDragOver,
  onDragLeave,
  onDrop,
  onDragEnd,
}
```

规则：

- 每个列表实例独立维护 `draggingId` / `overId`，不同列表之间不会互相响应。
- `scope` 用于表达作用域，例如：
  - `documents:work:<workId>:folder:<folderId|all>`
  - `folders:work:<workId>:parent:<parentId|root>`
  - `works-and-groups`
  - `book-groups`
- 通用层只计算 `orderedIds`，不直接调 IPC，不负责持久化。
- 调用方负责乐观更新与失败回滚；章节侧栏沿用现有“先改本地、失败恢复”的模式。
- 重复 ID、空 ID、拖到自身位置时不触发回调。
- 提供键盘替代：菜单「上移 / 下移」或 `Alt + ArrowUp/Down`，避免只能鼠标操作。

### 7.2 数据持久化边界

| 列表       | 排序字段                       | 作用域        |
| ---------- | ------------------------------ | ------------- |
| 章节       | `documents.sort_order`         | 按作品        |
| 文件夹     | `document_folders.order_index` | 按作品 + 父级 |
| 作品与分组 | `order_index`                  | 混合排序空间  |
| 书库分组   | 现有分组排序字段               | 全局          |

排序只改排序字段，不递增 `revision`，不改 `updated_at`。

### 7.3 不做的部分

跨列表拖拽（章节拖进另一个文件夹）需要目标文件夹校验、移动事务与排序重排，单独设计，不与同列表排序混用。

## 8. 长作品目录（1000+ 章）

### 8.1 轻量目录接口

新增命令：

```text
documents_tree
入参：{ input: { workId, query? } }
返回：DocumentTreeItem[]
```

`DocumentTreeItem`：

```ts
interface DocumentTreeItem {
  id: string
  workId: string
  folderId: string | null
  title: string
  sortOrder: number
  wordCount: number
  updatedAt: string
}
```

与 `documents_list` 的区别：

- 不返回 `preview`、`contentText`、`contentJson`。
- 不应用 200 / 500 的列表 limit。
- 返回当前作品全部未删除章节，按 `sort_order` 稳定排序。
- 服务端设置上限 `10000`；超过返回 `DOCUMENT_TREE_TOO_LARGE`，提示拆分作品。
- 标题搜索可在服务端完成，也可由前端对已加载元数据过滤；首期采用前端过滤，量大再下沉。

### 8.2 前端虚拟列表

- 将文件夹树扁平化为行列表，固定行高，只渲染视口 + overscan。
- 折叠文件夹只改变行集合，不改变 `sort_order`。
- 目录自动定位按“章节 id → 行索引 → scrollTop”计算。
- 1000 章时目录滚动、选中、搜索保持可用。

### 8.3 搜索与拖拽

- 搜索过滤时禁用拖拽，避免对“过滤后的子集”排序产生歧义。
- 清空搜索后恢复完整顺序与拖拽。
- 搜索结果点击打开章节，不清空搜索，除非用户主动清空。

### 8.4 导出分批

- 取消 500 章硬拒绝。
- 整本导出按批读取章节正文，例如每 20 章一批，避免一次性加载全部 TipTap JSON。
- 单文件导出设置总大小上限；超限时提示改用分章文件夹。
- 分章文件夹导出逐章写入，失败时清理已写入的临时文件。
- 导出过程上报进度，长任务可取消。

## 9. 统一导入导出

### 9.1 格式矩阵

| 来源          | TXT            | MD   | DOCX | EPUB          | PDF           |
| ------------- | -------------- | ---- | ---- | ------------- | ------------- |
| 写作作品      | ✅             | ✅   | 后续 | ✅            | ✅            |
| 写作单章      | ✅             | ✅   | 后续 | —             | —             |
| 书库 EPUB     | ✅             | ✅   | 后续 | ✅ 原文件优先 | ✅            |
| 书库 TXT / MD | ✅             | ✅   | 后续 | ✅            | ✅            |
| 书库 PDF      | 有文本层才支持 | 同左 | 后续 | 同左          | ✅ 原文件优先 |

导入：

| 目标 | TXT | MD  | DOCX | EPUB | PDF           |
| ---- | --- | --- | ---- | ---- | ------------- |
| 书库 | ✅  | ✅  | 后续 | ✅   | ✅            |
| 写作 | ✅  | ✅  | 后续 | 后续 | ❌ 不导入版式 |

### 9.2 导出粒度

- 写作：整部作品 + 单章。
- 书库：整本导出；章节勾选后续再加。

### 9.3 命令草案

```text
documents_export_chapter   { documentId, path, format }
writer_works_export        { workId, path, format, mode: 'single' | 'folder' }
books_export               { bookId, path, format }
```

- 三个 command 都调用同一个 `ExportService`，共享来源与渲染器。
- `format` 统一枚举：`txt | md | docx | epub | pdf`。
- `mode: folder` 仅对写作整本有效；书库整本先导出单文件。
- 命令返回 `{ path, bytes, format, warnings }`；warning 包含缺失图片、降级节点等。

### 9.4 书库导出来源

- EPUB：复用现有 EPUB 解析，XHTML → `ExportDocument`；图片复制到导出临时目录或嵌入目标格式。
- TXT / MD：复用文本 / Markdown 解析。
- PDF：只处理有文本层的 PDF；扫描件返回 `EXPORT_SOURCE_NO_TEXT`，OCR 后续再评估。
- EPUB / PDF 源导出同格式时，优先复制原文件，避免重新排版导致质量下降。
- 不处理 DRM；检测到加密或无法解析时返回 `EXPORT_DRM_PROTECTED` / `EXPORT_SOURCE_UNSUPPORTED`。

### 9.5 导入共享

- 新增 `ImportParser` 层，统一输出 `ImportDocument`（章节 + 块）。
- 书库导入：
  - 现有 EPUB / PDF / TXT / MD 流程保持不变；
  - DOCX 导入复用新解析层，再写入书库表。
- 写作导入：
  - TXT / MD 继续在现有转换链路上转 TipTap JSON；
  - DOCX 解析为中间模型后，再转 TipTap JSON；
  - 不把 EPUB / PDF 导入写作，因为写作不保存版式。
- 共享的是解析与中间模型，不强行共享数据库写入与页面流程。

## 10. 格式实现方案

### 10.1 TXT

- 段落之间空一行；标题以纯文本行输出；图片输出 `[图片：alt]`。
- UTF-8，无 BOM。
- 文件名清理 Windows 非法字符。

### 10.2 Markdown

- 复用现有 `markdownConversion` 的语义：标题、段落、引用、列表、加粗、斜体、删除线、代码、图片。
- 图片使用相对路径或占位，导出文件夹时复制资源。
- 无法无损转换的语法输出 warning，不静默丢失。

### 10.3 DOCX（设计 + spike，暂不实现）

候选：

- Rust `docx-rs`（MIT）。
- 前端 `docx`（MIT）。

建议优先 Rust，理由是导出管线统一；但必须先做 spike，验收：

- 中文标题、正文、粗体 / 斜体。
- 图片嵌入。
- 标题层级与段落样式。
- Word / WPS / LibreOffice 至少两种能正常打开。
- 编译时间、二进制体积、许可证可接受。

不承诺表格、脚注、复杂分栏等高级排版。

### 10.4 EPUB

- EPUB 3：`mimetype`、`META-INF/container.xml`、`OEBPS/content.xhtml`、`nav.xhtml`、样式与图片。
- 中文元数据与章节标题。
- 源为 EPUB 且无内容修改时，优先复制原文件。
- 需要新增 zip 相关依赖时更新 [DEPENDENCIES.md](../DEPENDENCIES.md)。

### 10.5 PDF

- 候选：Rust `printpdf` / `genpdf`，最终以 spike 结果为准。
- 中文字体必须使用 SIL OFL 字体（例如 Noto Sans SC / Source Han Sans）并嵌入子集；不打包商业字体。
- 处理分页、标题、段落换行、图片与页码。
- 源为 PDF 且目标为 PDF 时，优先复制原文件。
- PDF 文本提取（书库 PDF → 其他格式）单独 spike，扫描件不在本期范围。

### 10.6 字体与许可证

- 导出 PDF / DOCX 使用的字体必须允许嵌入与再分发。
- 新增字体或库前更新 [DEPENDENCIES.md](../DEPENDENCIES.md)，禁止 GPL / AGPL。
- 字体文件不进入用户文档内容，只作为渲染资源。

### 10.7 错误码

- `EXPORT_FORMAT_UNSUPPORTED`
- `EXPORT_SOURCE_NOT_FOUND`
- `EXPORT_SOURCE_UNSUPPORTED`
- `EXPORT_SOURCE_NO_TEXT`
- `EXPORT_DRM_PROTECTED`
- `EXPORT_TOO_LARGE`
- `EXPORT_ASSET_MISSING`
- `EXPORT_RENDER_FAILED`
- `EXPORT_WRITE_FAILED`
- `DOCUMENT_TREE_TOO_LARGE`

## 11. 分阶段实施

| 阶段 | 内容                                                                          | 交付标准                                                 |
| ---- | ----------------------------------------------------------------------------- | -------------------------------------------------------- |
| P1   | 共享 `ContextMenu` + 章节右键菜单 + 单章导出 TXT / MD                         | 菜单键盘可用；单章导出成功；现有作品卡片菜单迁移后无回归 |
| P2   | 抽 `useDragSort`，替换章节 / 文件夹 / 作品排序                                | 每个列表独立作用域；失败回滚；现有排序测试通过           |
| P3   | `documents_tree` + 虚拟列表 + 目录过滤 + 分批导出                             | 1000 章可滚动、可搜索、可拖拽、可导出；不再静默截断      |
| P4   | `ExportDocument` + Rust TXT / MD 渲染器；写作整本导出迁移；书库 TXT / MD 导出 | 写作与书库共用渲染器；TXT / MD 内容与编辑器一致          |
| P5   | EPUB / PDF 渲染；书库 EPUB / PDF / TXT / MD 整本导出                          | EPUB / PDF 可重新打开；PDF 源文本层可转；扫描件明确报错  |
| P6   | DOCX spike + 导出 + 导入；书库 PDF 文本提取完善                               | DOCX 在 Word / WPS 可打开；导入后章节结构正确            |

## 12. 测试与验收

### 12.1 单元测试

- `ExportDocument` 转换：TipTap、EPUB、TXT、MD 的块与行内样式。
- 每种格式渲染器：固定输入生成 golden file 或结构断言。
- 文件名清理、大小上限、缺失图片 warning、未知节点降级。
- 通用拖拽：顺序计算、重复 ID、空列表、失败回滚。
- 虚拟列表：窗口计算、折叠、搜索过滤。

### 12.2 集成测试

- 写作作品导出 TXT / MD / EPUB / PDF 到临时目录，重新读取校验内容。
- 书库 EPUB / TXT / MD / PDF 导出各格式，校验章节数与首段文本。
- 1000 章目录加载与导出，检查内存与耗时。
- DOCX / EPUB 解压校验内部结构。

### 12.3 前端组件测试

- 右键菜单：定位、边界、Esc、外部点击、键盘。
- 单章导出弹窗：格式切换、文件名、取消、失败提示。
- 拖拽：不同列表互不干扰，搜索时禁用拖拽。
- 虚拟列表：滚动后只渲染可见行。

### 12.4 手动冒烟

- Tauri 真机，不使用浏览器模式代替。
- 中文文件名、中文内容、图片、空章节。
- Word / WPS / LibreOffice 打开 DOCX。
- EPUB 阅读器打开 EPUB。
- PDF 阅读器打开 PDF，检查中文字体与分页。
- 浅色 / 深色 / 至少一套皮肤，100%–175% 缩放。

## 13. 风险与待决项

| 风险                     | 影响                                 | 应对                                               |
| ------------------------ | ------------------------------------ | -------------------------------------------------- |
| PDF 文本提取质量不稳定   | 书库 PDF 转 TXT / MD / DOCX 可能缺段 | spike 后确定支持边界；扫描件明确报错               |
| 中文 PDF 字体嵌入        | 乱码或文件过大                       | 使用 OFL 字体子集；固定测试样本                    |
| DOCX / PDF Rust 库成熟度 | 保真度不足或维护停滞                 | 先 spike；必要时回退前端 docx 库                   |
| 虚拟列表 + 拖拽          | 边缘滚动、跨屏拖拽复杂               | 先固定行高；仅允许可见行拖拽；边缘自动滚动单独测试 |
| 10000 章元数据           | 内存与渲染压力                       | 轻量字段；虚拟列表；超限提示拆分                   |
| 导出大文件阻塞 UI        | 无响应                               | 分批读取、进度事件、可取消                         |
| 图片缺失                 | 导出不完整                           | warning + 跳过；导出前可提示                       |
| DRM / 版权               | 无法导出或合规风险                   | 不绕过 DRM；只处理用户有权使用的内容               |
| 格式能力被过度承诺       | 用户预期落差                         | 明确 V1 不支持表格、脚注、复杂版式                 |

待决项：

- DOCX 选型：Rust `docx-rs` vs 前端 `docx`，以 spike 为准。
- PDF 渲染库：`printpdf` / `genpdf` 或其他，以中文排版测试为准。
- 书库 PDF 文本提取库与扫描件处理，后续评估。
- 是否把导出接入任务中心与取消机制，P3 前确认。

## 14. 平台边界

- 本期只设计 Windows 桌面。
- 文件对话框继续走 `src/platform/dialog`；Rust 侧路径、临时目录与清理逻辑必须限制在资料库或用户选择目录内。
- 不新增任意文件系统访问；capability 只开放导出所需的最小权限。
- Web、移动端与云导出不在本期设计范围。

## 15. 写作导入（TXT / MD / EPUB 先行）

### 15.1 目标

码字台「导入书籍」不再只按单章导入，而是由 Rust 解析整本书、按章节拆分，创建 `writer_work` + `documents`，用户可以直接继续编辑或续写。

当前 5 MB 单章限制会导致超过 5 MB 的 TXT 无法导入，这与“接手其他软件写好的整本书”不符。导入上限应改为整书级限制，而不是单章文件限制。

### 15.2 与书库导入的关系

共享文件解析与编码处理，不共享落库：

- 书库：`book` + `book_chapters` + 原文件 + 阅读定位。
- 写作：`writer_work` + `documents` + TipTap JSON。

现有能力：

- TXT / MD：`parse_text` 已支持 UTF-8 / UTF-16 / GB18030，并按 `第 X 章`、`第 X 卷`、`Chapter N` 切分目录。
- EPUB：目前只解析元数据与目录，不读取正文；需要新增 spine / XHTML 正文提取。
- PDF：目前只保存原文件并由 pdf.js 渲染，不提取正文，不能直接用于写作导入。

### 15.3 两阶段导入

```text
writer_import_prepare(path)
  -> { title, author, description, format, chapters[{ title, text }], warnings }

前端按格式转换每章：
  - markdown -> parseMarkdownToDocument
  - plain    -> plainTextToDocument
  - epub     -> 后续由 Rust 返回块结构或 HTML 再转换

writer_import_commit({ title, author, description, chapters[{ title, contentJson }] })
  -> { workId, title, chapters }
```

`writer_import_commit` 在一个事务内完成：

1. 创建 `writer_work`。
2. 按顺序创建 `documents`，写入 TipTap JSON、`content_text`、`word_count`。
3. 为每章写入初始版本。
4. 任一步失败整体回滚，不留下半个作品。

限制：

- prepare：单文件 ≤ 50 MB，章节 ≤ 5000。
- commit：单章 JSON ≤ 10 MB，章节 ≤ 5000，标题按写作规范校验 / 截断。
- 超过限制返回明确错误，不静默截断。

### 15.4 章节拆分

- TXT：复用 `parse_text` 的章节 `line_index`；章节正文从标题下一行开始，到下一章标题前结束。
- MD：在 TXT 规则上额外识别 `#` / `##` 标题；正文保留 Markdown，由前端转 TipTap，避免 Rust 重复实现 Markdown 语法。
- 没有识别到标题：整本作为单章「全文」。
- EPUB：按 nav / spine 顺序读取 XHTML，提取标题、段落与基础行内样式；图片、复杂 CSS、脚本降级并记录 warning。
- 标题行不重复写入正文。
- 段落规则：按非空行分段；连续空行合并，避免生成大量空段落。

### 15.5 UI 与错误

- 码字台导入支持多文件；每个文件执行 prepare → 转换 → commit。
- 成功后提示「已导入《书名》，N 章」；失败显示文件名与原因。
- 若当前在某个作品分组中，导入后移动到该分组。
- P4a 先同步导入；大文件后续接任务中心、进度与取消。
- 不显示不可用格式；EPUB 未实现前不出现在文件过滤器里。

### 15.6 实施顺序

1. **P4a**：TXT / MD 的 prepare + commit，章节拆分，事务落库。
2. **P4b**：EPUB 正文提取与导入。
3. **DOCX 导入**：已提前完成，按 Heading 1 拆章并转 Markdown。
4. **追加续写**：已实现，写作页可把整本追加到现有作品末尾。
5. **后续**：PDF 文本层导入、DOCX 导出。

### 15.7 非目标

- 追加到现有作品已实现；后续重名策略、跨文件夹追加与更细的冲突提示仍可继续完善。
- PDF 导入本期不做；DOCX 导入已完成，DOCX 导出后续。
- 图片、复杂版式、脚注、表格的完整保真不做，降级时给 warning。
- 不绕过 EPUB / PDF 的 DRM。

### 15.8 测试

- Rust：TXT GB18030、章节切分、无标题、超限、事务回滚、初始版本写入。
- 前端：prepare/commit 映射、Markdown 章节转换、导入成功 / 失败提示、分组移动。
- 手动：5 MB 以上 TXT、1000 章作品、中文标题、浅色 / 深色 / 皮肤与缩放。
