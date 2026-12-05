# 阅读器设计

> 状态：V1.0 基线
> 读者：前端、后端开发
> 上游：[ARCHITECTURE.md](ARCHITECTURE.md)
> 下游：[IPC_API.md](IPC_API.md)

## 1. EPUB

- 通过 epub.js 加载 EPUB，统一封装在 `ReaderAdapter` 后面，页面与业务层不直接调用引擎 API。
- 引擎选型与回退条件见 [ADR 0006](ADR/0006-epub-engine.md)；S1-1 验证结果见 [验证记录](validation/s1-1-epub-engines/README.md)。
- 保存 CFI 或等价稳定定位信息。
- 记录章节 href、阅读进度和视图偏好。
- 处理目录、分页、字体大小、行距、主题和高亮。
- EPUB 文件可能存在异常结构，需要错误隔离和导入校验。

## 2. PDF

- 使用 PDF.js。
- 阅读进度以页码为基础。
- 选区批注需要保存页面索引与页面坐标/文本定位信息。
- PDF 页面缩放和滚动位置应与阅读进度分开管理。
- 批注定位需要考虑页面缩放和旋转。

## 3. TXT / Markdown

- 支持基础文本读取。
- Markdown 阅读支持常见标题、列表、引用、代码块和链接。
- 大文件避免一次性执行昂贵的全文渲染。
- 对编码进行检测或提供编码错误提示。

## 4. 阅读定位抽象

不同格式使用不同定位结构，通过统一 `ReaderLocator` 类型封装：

- EPUB：CFI、章节 href。
- PDF：页码、坐标、选区文本。
- TXT/Markdown：字符偏移或段落锚点。

不要把 EPUB CFI、PDF 页码和文本偏移压缩为一个含义不清的 `position` 数值。

```ts
export type ReaderLocator =
  | { type: 'epub'; cfi: string; href?: string }
  | { type: 'pdf'; page: number; x?: number; y?: number }
  | { type: 'text'; offset: number }
```

## 5. 资源加载与 Tauri 安全

EPUB 与 PDF 的资源和文件访问必须经 Tauri 安全机制：

- 使用自定义 `asset` 协议读取托管文件，处理器限定在资料库 `library/`。
- 协议 scope 限定在资料库目录，前端只拿到相对路径拼出的 URL。
- 不开放任意本地文件访问，不向前端暴露绝对路径。
- 支持 `Range`，供 PDF.js 分块读取；EPUB 子资源（图片 / CSS / 字体）走同一协议。

> 方案见 [ADR 0007](ADR/0007-asset-protocol.md)，真实窗口验证见 [S1-3 记录](validation/s1-3-asset-protocol/README.md)。当协议不可用时，引擎仍可用 `ArrayBuffer` / `File` 打开作为兜底（S1-1 已验证）。

## 6. 阅读进度

- 进度按书籍唯一存储（`reading_progress.book_id` 唯一）。
- `locator_json` 保存格式相关定位。
- `progress_percent` 用于列表展示。
- 定时或翻页后 debounce 保存，避免频繁写库。

## 7. 高亮与批注

- 高亮保存 `locator_json` 与 `selected_text`。
- 批注关联 `highlight_id`。
- 定位失败时降级到「章节 + 选中文本」匹配。
- 缩放、旋转变化不得破坏既有定位。

## 8. 性能

- 大文件解析放后台任务。
- 避免在 Vue 响应式系统中长期保存超大 PDF 页面对象或完整 EPUB 资源树。
- 缩略图与缓存异步生成。
