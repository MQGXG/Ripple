# ADR 0007：托管资源协议

- 状态：已接受（V1）
- 日期：2026-12-05
- 相关：[SPIKES.md](../SPIKES.md)、[SECURITY.md](../SECURITY.md)、[READER.md](../READER.md)、[S1-3 验证记录](../validation/s1-3-asset-protocol/README.md)

## 背景

EPUB 的图片、CSS、字体与 PDF 分块读取都需要前端按 URL 加载托管文件。要求：只能访问资料库 `library/` 内的文件，不能暴露任意绝对路径；epub.js 与 PDF.js 都要能直接用；PDF.js 需要 HTTP Range；避免把整本书通过 IPC 传进前端。

候选方案：

1. Tauri 自定义 URI scheme（`register_uri_scheme_protocol`），处理器内做路径收敛；
2. Tauri 内置 `convertFileSrc` + `assetProtocol.scope`；
3. 受控 command 按需返回字节。

## 决策

采用**自定义 `asset` URI scheme**，处理器限定在 `<app_data>/library`，前端只拿到相对路径拼出的 URL。

### 请求处理

- URL 形如 `http://asset.localhost/<相对路径>`（Windows）。前端入口：`src/services/ipc/assets.ts` 的 `libraryAssetUrl`，逐段 `encodeURIComponent`。
- 对 URI path **只做一次**百分号解码，再交给 `resolve_within`：拒绝绝对路径、`..`、盘符、反斜杠穿越与 `\0`。
- 越界返回 403，非法编码 400，未命中 404，Range 不可满足 416。
- 支持 `GET` / `HEAD` / `OPTIONS`；单段 `Range` 返回 206 与 `Content-Range`，多段或不合法 Range 退回完整 200。
- 响应头固定 `Content-Type`、`Content-Length`、`Accept-Ranges: bytes`、`Cache-Control: no-cache`；按扩展名映射 MIME。
- 因自定义协议与页面跨源，附带 `Access-Control-Allow-Origin: *` 与 `Access-Control-Expose-Headers`，并处理 `Range` 预检。

### 未采用方案

| 方案 | 否决理由 |
|---|---|
| `convertFileSrc` + `assetProtocol.scope` | scope 面向任意文件系统路径，与「只开放资料库」的边界不完全吻合；Range、HEAD、CORS 与解码策略不可控。 |
| 受控 command 返回字节 | 整本 EPUB / PDF 走 IPC 内存拷贝，大文件成本高；PDF.js 的 Range 无法利用。保留为协议不可用时的兜底（`ArrayBuffer` / `File` 打开，已在 S1-1 验证）。 |

## 理由

- 路径收敛逻辑在 Rust 侧集中，前端无法绕过；比散落在 command 里的校验更不易漏。
- 自定义协议天然支持子资源（图片 / CSS / 字体）与 Range，满足 EPUB 与 PDF 两类引擎。
- `ReaderAdapter` 之后仍可替换加载方式，协议只是 V1 实现。

## 代价与风险

- 处理器当前用 `std::fs::read` 整文件读入内存；≥ 50 MB 文件需改为流式或分块。列为 M2 门禁。
- 仅实现单段 Range；多段请求退回完整响应，客户端仍可工作。
- `Access-Control-Allow-Origin: *` 使 WebView 内任意源页面都能读取资料库文件。协议主机只在应用 WebView 内可达，当前风险可接受；M2 收紧为应用来源白名单。
- 无 `ETag` / `Last-Modified`，缓存策略为 `no-cache`，重复打开会重新读取。M2 视性能再评估。

## 影响

- `src-tauri/src/infrastructure/protocol/mod.rs` 是唯一入口，带单元测试（解码、穿越、Range、HEAD、CORS、错误码）。
- CSP 在 [tauri.conf.json](../../src-tauri/tauri.conf.json) 中放开 `asset:` / `http://asset.localhost` 到 `connect-src`、`img-src`、`media-src`、`font-src`、`frame-src` 与 `worker-src`。
- capability 仍只保留 `core:default`；自定义协议不受 capability 权限列表约束，边界由处理器保证。
- 前端不得拼接绝对路径；只能传资料库内相对路径。
