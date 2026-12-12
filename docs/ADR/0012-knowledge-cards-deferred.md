# ADR 0012：知识卡片与通用关系延后到 V1 之后

- 状态：已接受
- 日期：2026-12-12
- 相关：[PRD.md](../PRD.md)、[CURRENT_STATE.md](../CURRENT_STATE.md)、[ADR 0009](0009-writer-knowledge-domain.md)

## 背景

`PRD.md` 的 V1 范围曾把“知识卡片”列入知识整理模块，`0001_init.sql` 也预留了 `knowledge_cards` 与 `relations` 两张表。但截至 2026-12-12：

- 两张表没有任何读写代码、IPC 命令或前端页面。
- 写作知识域已经按实体拆分为 `memos`、`writer_characters`、`writer_foreshadows`、`documents` 等独立表，并由各自的 application service 管理。
- 现有标签、引用、摘录、笔记已经覆盖 V1 的主要整理与回溯工作流。
- 通用 `relations` 表需要额外的目标存在性、归属、权限和多态校验，直接开放容易重蹈 `kind` 万能表的问题。

继续把“知识卡片”留在 V1 范围，会让验收清单与代码事实不一致；立即实现完整卡片 / 关系图又会扩大 V1 范围并引入新的数据模型决策。

## 决策

1. V1 不开放知识卡片与通用关系的 UI、IPC 与业务流程。
2. `knowledge_cards`、`relations` 表保留为未来扩展点，不写入、不删除、不修改结构。
3. `PRD.md` 的 V1 范围、`README.md` 的能力说明与 `ACCEPTANCE.md` 的验收口径同步调整为“知识卡片与通用关系 V1 不包含”。
4. 未来实现时重新立项，先补 ADR，明确实体建模、标签 / 引用关联与 UI 范围，再新增 migration 和 service。

## 后果

- V1 验收不再包含知识卡片，减少范围漂移。
- 现有独立实体（备忘录、角色、伏笔、摘录、笔记）继续按各自领域演进，不强行合并。
- `knowledge_cards`、`relations` 仍属于未使用表，`CURRENT_STATE.md` 继续标注为预留。
- 若产品决定提前实现，需要恢复本 ADR 并更新范围文档，不能只加前端页面绕过数据模型。
