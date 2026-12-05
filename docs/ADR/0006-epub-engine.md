# ADR 0006：EPUB 引擎选型

- 状态：已接受（V1）
- 日期：2026-12-05
- 相关：[SPIKES.md](../SPIKES.md)、[READER.md](../READER.md)、[DEPENDENCIES.md](../DEPENDENCIES.md)、[S1-1 验证记录](../validation/s1-1-epub-engines/README.md)

## 背景

EPUB 是 Ripple 阅读能力的核心。需要一个能在 Tauri 2 + WebView2 中稳定渲染、支持目录、分页、定位（CFI）、选区与高亮的引擎。候选为 epub.js、foliate-js、Readium Web Toolkit。

先前 [DEPENDENCIES.md](../DEPENDENCIES.md) 将 epub.js 定为默认方案，但要求用真实样本验证，问题超过 3 类才换。S1-1 已完成首轮验证。

## 决策

V1 采用 **epub.js**，并由 `ReaderAdapter` 隔离。理由：

1. 9 本真实样本在渲染、目录、CFI、翻页、选区上零失败类别，满足既定决策线。
2. API 与示例丰富，单人维护成本最低，符合既有选型取向。
3. 通过 `ArrayBuffer` 打开可行，适配 Tauri 下「IPC 取字节」的加载方式。

同时保留 **foliate-js（上游 MIT 原仓库）** 作为回退实现。回退触发条件：M2 集成阶段以下四类问题中出现 3 类：

1. 脚注跳转 / 返回不可用或错位；
2. 加密字体或自定义字体加载失败；
3. 大文件（≥ 50 MB）打开超时或翻页卡顿；
4. Tauri 受控协议下图片 / CSS / 字体子资源加载失败。

## 被否方案

| 方案 | 否决理由 |
|---|---|
| foliate-js | 能力足够且有 Tauri 2 落地先例，但不在 npm、无官方 TypeScript 类型、文档少；当前不作为默认，保留为回退。注意 readest 的 fork 为 AGPL，只能使用上游 MIT 源码。 |
| Readium Web Toolkit | EPUB 3 规范最完整，但包体与 API 复杂度高，对 V1 过度设计。 |

## 理由

- 已测维度没有出现需要换引擎的失败类别，按既定决策线不应为「更强」而承担未知迁移成本。
- 适配层已写入项目约束，换引擎是换实现而非重写功能。
- 先把阅读体验跑通，再用真实集成结果决定是否回退，避免过早优化。

## 代价

- 接受 epub.js 维护较慢的长期风险。
- 复杂表格、跨栏图片可能需要局部补丁。
- 需要在 M2 补做 Tauri 协议与大文件验证。

## 影响

- `ReaderAdapter` 必须封装：打开书籍、获取目录、翻页、CFI 读写、选区与高亮渲染；页面与业务层不得直接调用 epub.js。
- 引入 epub.js 时在 [DEPENDENCIES.md](../DEPENDENCIES.md) 记录版本与许可证，并确认传递依赖合规。
- S1-1 的遗留验证清单作为 M2 集成门禁，未通过则重新评估本 ADR。
- 若触发回退，新增 ADR 修订本决策，不在代码中静默替换。
