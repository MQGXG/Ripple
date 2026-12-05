# S1-3 托管资源协议 验证记录

- 版本：0.0.0（提交前）
- 日期：2026-12-05
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放（2560×1440）
- 依赖：epubjs 0.3.93、pdfjs-dist 5.7.284

## 目标

确认前端能通过受控协议安全读取资料库文件，并且 epub.js 与 PDF.js 在**真实 Tauri 窗口**（非浏览器）中都能加载，不暴露任意路径。

## 方法

1. 加固 `asset` 协议处理器：单次百分号解码、`resolve_within` 收敛、Range / HEAD / OPTIONS、CORS、按扩展名 MIME。
2. Rust 单元测试覆盖解码、穿越、Range、HEAD、CORS 与错误码。
3. 在 `build/s3-asset-protocol/` 建临时验证页，通过 CDP 驱动真实 Tauri WebView2 加载：
   - `fetch` 直接请求 EPUB、PDF、HEAD、Range、404、编码穿越、中文文件名；
   - epub.js 用 `http://asset.localhost/...` 打开并渲染封面、读取目录；
   - epub.js 额外用 `ArrayBuffer` 打开；
   - PDF.js 用该 URL 渲染第一页。
4. 截图与原始结果归档。

## 结果

| 检查项 | 结果 | 证据 |
|---|---|---|
| EPUB `fetch` | 200，`application/epub+zip`，414345 字节 | `result.json` |
| PDF `fetch` | 200，`application/pdf`，90191 字节 | `result.json` |
| `HEAD` | 200，无 body，`Content-Length` 正确 | `result.json` |
| `Range: bytes=0-1023` | 206，`Content-Range: bytes 0-1023/90191`，1024 字节 | `result.json` |
| 文件不存在 | 404 | `result.json` |
| 编码穿越 `..%2f..%2f..%2fWindows%2fwin.ini` | 403（服务端解码后拒绝） | `result.json` |
| 中文文件名 | 200，解码正确 | `result.json` |
| epub.js 渲染 | 通过，封面显示，16 个 spine，目录 14 项，CFI 可读 | `protocol-epub-pdf.png` |
| epub.js `ArrayBuffer` 打开 | 通过 | `result.json` |
| PDF.js 渲染 | 通过，2 页，首屏渲染成功 | `protocol-epub-pdf.png` |
| 控制台错误 | 0 | `result.json` |
| Rust 协议单元测试 | 32 passed | `cargo test` |

补充说明：

- 浏览器会把 `%2e%2e` 当作 `..` 在发出前归一化，所以穿越用例改用编码斜杠 `..%2f...`，确保服务端收到后解码才出现 `../`，验证返回 403。
- 首屏 `textLength` 为 0，是因为 Alice 第一页是纯封面图片；图片计数为 1，渲染正常，不代表文本提取失败。
- 首轮测试出现过 1 个 epub.js 内部 `replaceCss` 报错，定位为验证脚本在 `book.ready` 后立即 `destroy()` 与内部异步竞争；改为不立即销毁后归零，非引擎或协议问题。

## 未验证项

- ≥ 50 MB EPUB / PDF 的打开耗时与内存占用（处理器当前整文件读入）。
- 多段 Range 请求（当前退回完整 200）。
- 加密字体、自定义字体子资源在协议下的加载。
- 生产打包模式（`tauri://localhost`）与开发模式（`http://localhost:1420`）的来源差异。
- 125% / 150% / 175% 缩放下的实际像素。

## 遗留问题

- `Access-Control-Allow-Origin: *` 需在 M2 收紧为应用来源白名单。
- 大文件应改为流式 / 分块读取。
- 这些项已列入 M2 集成门禁。

## 产出

- [ADR 0007：托管资源协议](../../ADR/0007-asset-protocol.md)
- [SECURITY.md](../../SECURITY.md) 协议边界更新
- [READER.md](../../READER.md) 资源加载说明
- [DEPENDENCIES.md](../../DEPENDENCIES.md) 依赖状态

原始临时页面与驱动脚本位于 `build/s3-asset-protocol/`，已随清理删除，未入库。
