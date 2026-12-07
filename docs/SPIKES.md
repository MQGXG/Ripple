# 技术验证项（Spike）

> 状态：V1.0 基线
> 读者：全体开发
> 上游：[DEPENDENCIES.md](DEPENDENCIES.md)、[ROADMAP.md](ROADMAP.md)
> 下游：各 ADR

选型不靠拍脑袋，靠限时验证。每个 spike 控制在 1 天内，产出结论写入对应 ADR 或本文件。

## 1. M0 验证项

### S0-1 中文输入法（IME）

| 项 | 内容 |
|---|---|
| 状态 | 编辑器已接入；Windows WebView2 中文输入、撤销与粘贴正式冒烟仍待做 |
| 目标 | 确认 TipTap / ProseMirror 在中文输入下稳定 |
| 方法 | 微软拼音输入、长按选词、撤销重做、跨段粘贴、选区替换 |
| 通过标准 | 不丢字、不跳光标、撤销栈正确、粘贴不乱序 |
| 不通过 | 记录触发条件，评估升级 TipTap 或调整扩展 |
| 产出 | 验证记录 + 录屏截图（≤ 300 KB） |

### S0-2 Markdown 往返

| 项 | 内容 |
|---|---|
| 状态 | 基础转换与自动化测试已接入；20 个真实样本往返、损失清单与正式结论仍待做 |
| 目标 | 确认 Markdown ↔ TipTap JSON 的损失可接受 |
| 对比 | `@tiptap/markdown`、`tiptap-markdown`、自写 serializer |
| 样本 | 20 个典型文档：标题、列表、引用、代码块、图片、链接、表格 |
| 通过标准 | 损失项可列举、不影响主要内容、无静默丢内容 |
| 产出 | 损失清单 + 选型结论，更新 ADR 0004 |

### S0-3 自定义节点

| 项 | 内容 |
|---|---|
| 状态 | 后续；V1 不做自定义节点 |
| 目标 | 确认能扩展「摘录引用块」「来源锚点」节点 |
| 方法 | 定义 Node、存入 `content_json`、读取还原、Markdown 导出降级 |
| 通过标准 | 节点可持久化、可渲染、导出不报错 |
| 产出 | 最小示例代码 + 结论 |

### S0-4 IPC 往返

| 项 | 内容 |
|---|---|
| 目标 | 打通 `system_get_app_info` 的最小 IPC |
| 方法 | Vue 调用 `invoke` → Rust command → 返回 DTO |
| 通过标准 | 类型正确、错误结构统一、开发与打包模式都可运行 |
| 产出 | 可运行的骨架 + 验证记录 |

### S0-5 E2E 可行性

| 项 | 内容 |
|---|---|
| 目标 | 确认 Tauri 应用的端到端测试路径 |
| 对比 | WebdriverIO + `tauri-driver`、Playwright + WebView2 CDP |
| 通过标准 | 能启动应用、点击、断言窗口内容 |
| 产出 | 选型结论，更新 DEPENDENCIES 缺口 |

## 2. M1 验证项

### S1-1 EPUB 兼容性

| 项 | 内容 |
|---|---|
| 状态 | 已完成（功能验证），Tauri 集成待 M2 复验 |
| 目标 | 判断 epub.js 是否满足核心阅读体验 |
| 对比 | epub.js、foliate-js、Readium Web Toolkit |
| 样本 | 9 本真实 EPUB（脚注、图片、竖排、目录、复杂表格）；大文件与加密字体待补 |
| 通过标准 | 渲染成功率、目录正确、脚注可跳转、图片正常 |
| 决策线 | 问题超过 3 类则评估替代方案 |
| 结论 | 已测维度零失败，V1 采用 epub.js，foliate-js 作为回退；详见 [验证记录](validation/s1-1-epub-engines/README.md) 与 [ADR 0006](ADR/0006-epub-engine.md) |
| 产出 | 对比报告，更新 ADR（新增或修订） |

### S1-2 中文分词

| 项 | 内容 |
|---|---|
| 目标 | 确定 FTS5 的中文索引方案 |
| 对比 | `jieba-rs` 切词、2-gram、自定义 tokenizer |
| 样本 | 50 条真实查询 + 中文语料 |
| 指标 | 召回率、精确率、索引大小、查询耗时 |
| 通过标准 | 常用查询可命中，耗时 < 300 ms |
| 产出 | 结论写入 ADR，更新 [SEARCH.md](SEARCH.md) |

### S1-3 EPUB / PDF 资源协议

| 项 | 内容 |
|---|---|
| 状态 | 已完成，见 [验证记录](validation/s1-3-asset-protocol/README.md) 与 [ADR 0007](ADR/0007-asset-protocol.md) |
| 目标 | 确定前端如何安全读取托管文件 |
| 对比 | Tauri 自定义协议、`convertFileSrc`、受控 command |
| 通过标准 | scope 限定资料库、epub.js 与 PDF.js 都能加载、不暴露任意路径 |
| 结论 | 采用自定义 `asset` 协议，处理器限定 `library/`；解码后拒绝穿越；支持 Range / HEAD / CORS。真实 Tauri WebView2 中 epub.js 与 PDF.js 均加载成功，控制台零错误 |
| 产出 | 协议实现 + 单元测试 + CSP 配置，写入 ADR 0007（自定义协议不受 capability 权限列表约束，边界由处理器保证） |

### S1-4 SQLx 校验模式

| 项 | 内容 |
|---|---|
| 状态 | 已完成，见 [DATABASE.md](DATABASE.md) 第 10 节 |
| 目标 | 确定用编译期 `query!` 还是运行时 `query` |
| 对比 | `DATABASE_URL` 在线校验、`.sqlx` 离线缓存、运行时查询 |
| 通过标准 | CI 可复现、开发体验可接受、不泄露数据库 |
| 结论 | V1 保持运行时 `query` / `query_as` + `FromRow`；SQL 只出现在 repository，用内存库集成测试兜底；不引入 `DATABASE_URL` / `.sqlx` 离线缓存 |
| 产出 | 查询模式约定，更新 [DATABASE.md](DATABASE.md) |

### S1-5 WAL 一致性备份

| 项 | 内容 |
|---|---|
| 目标 | 确认 WAL 模式下备份可用 |
| 方法 | SQLite Backup API 与 `VACUUM INTO` 对比 |
| 通过标准 | 备份可恢复、哈希校验通过、无损坏 |
| 产出 | 结论写入 [BACKUP.md](BACKUP.md) |

## 3. 记录模板

```markdown
# SX-X <验证项> 记录

- 日期：
- 环境：Windows 版本 / 缩放 / 依赖版本
- 时间盒：

## 目标

## 方法

## 结果

| 项 | 结果 | 证据 |
|---|---|---|

## 结论

- 采用：
- 放弃：
- 遗留问题：

## 后续

- 需要更新的文档 / ADR：
```

验证证据放 `docs/validation/<任务名>/`，遵守 [validation/README.md](validation/README.md) 的限额。
