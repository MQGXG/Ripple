# ADR 0004：采用 TipTap 3 作为富文本编辑器

- 状态：已接受（M4 已接入；S0-1 / S0-2 正式验证待做）
- 日期：2026-12-04
- 相关：[0003-rich-text-storage.md](0003-rich-text-storage.md)、[DEPENDENCIES.md](../DEPENDENCIES.md)、[SPIKES.md](../SPIKES.md)

## 背景

写作模块需要富文本编辑器，同时兼容 Markdown 导入导出。约束：

- 富文本为主，Markdown 兼容（蓝图 3.3）。
- `documents.content_json` 是唯一真相源（ADR 0003）。
- Vue 3 + TypeScript。
- 本地长期存档，需要稳定的序列化格式。
- 单人本地，V1 无实时协作。
- 所有依赖必须开源、免费、可商用。

## 候选对比

| 方案 | Vue 支持 | Markdown | JSON 稳定 | 可定制 | 包体积 | 结论 |
|---|---|---|---|---|---|---|
| **TipTap 3** | 官方 `@tiptap/vue-3` | 官方 `@tiptap/markdown`（较新） | 强 | 强 | 中 | 采用 |
| Lexical | 社区 `lexical-vue`，弱于 React | 弱 | 中 | 强 | 小 | 不采用 |
| Slate | 生态冷 | 弱 | 弱 | 极强 | 小 | 不采用 |
| ProseMirror 原生 | 无框架绑定 | 需自建 | 最强 | 最强 | 中 | 不采用 |
| Milkdown | 官方 Vue | Markdown 优先 | 中 | 中 | 中 | 不采用 |
| BlockNote | React 为主 | 弱 | 中 | 受限 | 大 | 不采用 |
| Quill 2 | 有封装 | 弱 | 中 | 中 | 小 | 不采用 |
| CodeMirror 6 | 官方 | 原生 Markdown | 文本 | 强 | 小 | 仅用于源码模式 |

## 决策

采用 **TipTap 3** 作为富文本主编辑器；CodeMirror 6 仅用于 Markdown 源码模式。

## 理由

1. ProseMirror schema 严格，JSON 结构长期稳定，适合版本快照与迁移。
2. Vue 绑定由官方维护，升级跟得上。
3. 扩展模型适合自定义节点（引用块、摘录卡片、来源锚点）。
4. 核心 MIT，V1 不需要付费扩展。
5. 社区资料多，遇到 IME、粘贴、撤销栈问题容易找到答案。

## 代价

- 包体积中等，ProseMirror 全家桶需要按需引入。
- Markdown 往返不无损，需要明确支持子集。
- `@tiptap/markdown` 较新，边界情况需验证。
- TipTap 3 相对 v2 有 breaking change。

## 约束

- 只使用 MIT 核心与 `@tiptap/extension-*` 开源扩展。
- 不使用 Pro 扩展：Collaboration、Comments、Version History、AI、Conversion。
- 文档版本由自有 `document_versions` 表实现，不依赖 TipTap 付费能力。
- TipTap 必须包在 `EditorAdapter` 后面，页面不直接依赖 TipTap API。

## 风险与验证

| 风险 | 验证方式 | 通过标准 |
|---|---|---|
| 中文 IME 异常 | 微软拼音输入、长按选词、撤销、粘贴 | 不丢字、不跳光标 |
| Markdown 往返损失 | 20 个典型文档走 `md → JSON → md` | 损失项可列举且可接受 |
| 自定义节点 | 新增摘录引用块 | 能存 JSON、能降级导出 |
| 包体积 | 构建产物分析 | 首屏可接受 |

以上验证在 M4 阶段 5 执行；S0-1 / S0-2 未通过前，不把中文输入与 Markdown 往返写成已验证。

未通过则回退方案：`tiptap-markdown` 社区包，或自写 serializer；不轻易更换编辑器。

## 影响

- `documents.content_json` 为权威内容，`content_text` 为派生字段。
- 空文档使用 `{ "type": "doc", "content": [] }`。
- 扩展按功能拆分，不在单个组件中堆叠全部扩展。
