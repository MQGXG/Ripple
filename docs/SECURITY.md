# 安全、可靠性与性能

> 状态：V1.0 基线
> 读者：全体开发
> 上游：[ARCHITECTURE.md](ARCHITECTURE.md)
> 下游：[TESTING.md](TESTING.md)

## 1. 安全

- Tauri capability 只开放必要权限。
- 不允许前端任意读取整个磁盘。
- IPC 命令校验路径、文件大小和参数。
- 防止路径穿越，所有托管文件路径必须规范化并限制在资料库目录内。
- 外部链接使用安全的打开策略。
- 导入文件按不可信输入处理，不执行文件内脚本。
- 不把用户文档内容写入不必要的日志。

### 文档与图片安全（M4）

- 文档图片只接受 PNG / JPEG / WebP / GIF，≤ 10 MB，校验文件魔数；不执行 SVG。
- 图片写入 `library/attachments/<sha256>.<ext>`；内容 JSON 只保存 `attachments/` 相对路径。
- 拒绝绝对路径、`..`、盘符、`file://`、`javascript:`、`data:` 图片地址。
- Markdown 导入不抓取远程图片，不自动读取 Markdown 文件旁的本地图片；无法处理时显式警告。
- 文档链接只允许 `http` / `https` / `mailto`，拒绝可执行或内联数据协议。
- 彻底删除文档时按引用计数清理资源；文件删除失败写 `pending_cleanup`，不能只删数据库记录。

### Tauri 权限清单（基线）

| 能力                 | 用途                    | 是否默认开启                 |
| -------------------- | ----------------------- | ---------------------------- |
| 文件对话框           | 选择导入文件 / 备份目录 | 是                           |
| 应用数据目录         | 定位资料库              | 是                           |
| 自定义资源协议       | 读取托管 EPUB / PDF / 文档图片 | 是（scope 限资料库）         |
| 窗口主题             | 独立阅读窗标题栏跟随应用主题 | 是                       |
| 窗口控制             | 主窗口最小化 / 最大化 / 关闭与拖动 | 是（仅主窗口 main）     |
| 窗口全屏             | 阅读页进入 / 退出全屏   | 是（仅 set / is fullscreen） |
| 打开外部链接         | 打开帮助与官网          | 是                           |
| Shell / 任意文件系统 | —                       | 否                           |

实际 capability 文件在 M0 配置，遵循最小权限。

### 窗口与 WebView 行为

- 主窗口标题栏由前端自绘，颜色跟随语义 token；独立阅读窗通过 `core:window:allow-set-theme` 与应用浅色/深色主题同步。主窗口额外开放 `allow-minimize`、`allow-toggle-maximize`、`allow-close` 与 `allow-start-dragging`，只作用于 `main` 窗口。
- 阅读页全屏只开放 `core:window:allow-is-fullscreen` 与 `core:window:allow-set-fullscreen`，离开阅读页时退出全屏。
- 应用页面与 EPUB iframe 都阻止默认 `contextmenu`，避免 WebView2 的刷新、打印、检查菜单。
- F12 / Ctrl+Shift+I 只在开发模式可用；生产构建默认不启用 devtools。
- 禁用默认右键菜单后仍可用 `Ctrl+C` 复制文本；若需要右键复制，应实现应用自己的菜单。

### asset 协议

- 协议名 `asset`，Windows 下 URL 形如 `http://asset.localhost/<相对路径>`。
- URI path 只做一次百分号解码，再收敛到资料库 `library/`；拒绝绝对路径、`..`、盘符、反斜杠穿越与 `\0`（见 [ADR 0007](ADR/0007-asset-protocol.md)）。
- 只读取文件，不执行内容；非法编码 400，越界 403，未命中 404，Range 不可满足 416。
- 支持 `GET` / `HEAD` / `OPTIONS` 与单段 `Range`（206），供 PDF.js 分块读取。
- CORS 仅对白名单来源返回 `Access-Control-Allow-Origin`：`http://localhost:1420`、`http://127.0.0.1:1420`、`http://tauri.localhost`、`https://tauri.localhost`、`tauri://localhost`；其他来源不返回该头。
- CSP 已允许 `asset:` 与 `http://asset.localhost` 到 `connect-src`、`img-src`、`media-src`、`font-src`、`frame-src`、`worker-src`。
- 实现：`src-tauri/src/infrastructure/protocol/mod.rs`；前端 URL 生成：`src/services/ipc/assets.ts`。
- S1-3 已在真实 Tauri WebView2 中验证 epub.js 与 PDF.js 加载，见 [验证记录](validation/s1-3-asset-protocol/README.md)。
- M2 待补：大文件流式读取、缓存校验头。

## 2. 可靠性

- 所有重要写入使用事务。
- 自动保存失败不能静默丢弃内容。
- 文档保存使用 `revision` 乐观锁；旧 revision 写入必须拒绝并返回明确错误。
- 导入、删除和恢复提供失败补偿。
- 数据库迁移前进行备份或具备可恢复策略。
- 关键服务编写单元测试与集成测试。

## 3. 性能

- 书库列表使用分页或虚拟滚动。
- 大文件解析采用后台任务。
- 封面和缩略图异步生成并缓存。
- 搜索索引增量更新。
- 编辑器保存使用 debounce 与请求串行/版本控制。
- 写作保存默认 1000ms 防抖、5000ms 最大等待；内容 JSON 上限 10 MB，避免单次保存无界增长。
- 避免在 Vue 响应式系统中长期保存超大 PDF 页面对象或完整 EPUB 资源树。

## 4. 诊断与日志

- 日志分级：error / warn / info / debug。
- 日志不记录文档正文、搜索词、剪贴板内容与用户设置。
- 崩溃或异常提供导出诊断包，仅含版本、系统、错误码与调用栈。
- 诊断包不包含资料库文件。

## 5. 数据安全

- 备份使用 SHA-256 校验。
- 恢复前先校验，失败保留原资料库。
- 数据库文件与备份文件不放进缓存目录。
- 卸载时是否保留资料库需明确策略（V1 建议保留并提示路径）。

## 6. 性能基线（待 M0 实测补充）

| 场景             | 目标       |
| ---------------- | ---------- |
| 冷启动到可交互   | < 3 s      |
| 书库 1000 本滚动 | 无明显掉帧 |
| 打开 10 MB EPUB  | < 2 s 首屏 |
| 全局搜索         | < 300 ms   |
| 自动保存写库     | < 50 ms    |
