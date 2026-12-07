# ADR 0003：富文本以 TipTap JSON 为唯一真相源

- 状态：已接受
- 日期：2026-01-01

## 背景

写作同时需要富文本体验与 Markdown 兼容。可选方案：以 Markdown 为唯一存储、以 HTML 为存储、以 TipTap JSON 为存储。

## 决策

以 **TipTap JSON** 作为富文本内容的主要持久化格式；Markdown 仅用于导入、导出与源码模式。

## 理由

- JSON 结构完整保留编辑器语义，避免往返转换丢失格式。
- Markdown 无法表达所有富文本结构（如复杂嵌套、扩展节点）。
- 若以 Markdown 为真相源，编辑器每次加载都要解析，且转换损失不可逆。
- 单一真相源可避免编辑状态不一致。

## 代价

- 需要实现 Markdown ↔ TipTap JSON 双向转换。
- 数据库存储 JSON 体积较大，`content_text` 需同步维护用于搜索。

## 影响

- `documents.content_json` 为权威内容，`content_text` 为派生字段。
- Markdown 导入时解析入库，导出时由 JSON 生成。
- 无法无损转换的节点保留扩展数据并提示用户。
- 禁止 TipTap 与 CodeMirror 同时对同一内容做双向实时编辑。
- V1 首版不实现源码模式；源码模式保留为后续独立视图，切换时整体转换。
- 默认空文档使用 `{ "type": "doc", "content": [] }`。
