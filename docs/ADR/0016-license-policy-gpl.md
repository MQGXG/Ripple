# ADR 0016：项目采用 GPL-3.0-only

- 状态：已接受
- 日期：2026-12-15
- 取代：[ADR 0013](0013-license-policy.md)
- 相关：[README.md](../../README.md)、[LICENSE](../../LICENSE)、[ADR 0005](0005-dependency-policy.md)

## 背景

ADR 0013 曾选择 **MIT OR Apache-2.0** 双许可，理由是采用率、生态兼容和商业友好度。但项目作者的核心诉求是防止他人将 Ripple 的代码修改后闭源分发并获利；宽松许可允许这种行为，无法满足该目标。

项目仍希望保持 OSI 开源，并允许自己收费销售，只是要求对外分发衍生作品时遵守 copyleft 义务。因此改选 **GPL-3.0-only**：

- 他人可以商业使用、修改、再分发或收费销售，但对外分发衍生作品时必须按 GPLv3 提供对应源码；
- 不能把 Ripple 直接嵌入闭源商业软件而不履行 GPL 义务；
- 普通 GPL 不要求仅作为网络服务（SaaS）使用时公开源码；如未来提供在线服务且需要约束 SaaS，再单独评估 AGPL；
- 选择 GPLv3 而非 GPLv2，因为现有依赖（如 PDF.js 为 Apache-2.0）与 GPLv2 不兼容，与 GPLv3 兼容。

## 决策

1. 项目自身代码采用 **GPL-3.0-only**（不接受 GPLv3 的“或任何更高版本”）。
2. 根目录维护 `LICENSE`（GNU GPL v3 全文）；`src-tauri/LICENSE` 为安装包内使用的 GPLv3 全文。
3. 移除 `LICENSE-MIT` 与 `LICENSE-APACHE`。
4. `package.json`、`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json` 的许可证字段改为 `GPL-3.0-only`。
5. README、发布文档与第三方声明明确项目采用 GPL-3.0-only，并保留版权声明 `Copyright (C) 2026 Ripple 观澜 (https://github.com/MQGXG/Ripple)`。
6. 第三方依赖政策保持 [ADR 0005](0005-dependency-policy.md)：继续优先仅使用 MIT、Apache-2.0、BSD、ISC、SIL OFL 1.1、Public Domain 等宽松许可依赖，禁止引入 GPL / AGPL 第三方依赖，以保留未来调整项目许可证或商业双许可的灵活性。
7. 商标、品牌、Logo 不随代码许可证授权，仍需单独的品牌使用政策。
8. 引入外部贡献前必须先建立贡献授权机制（CLA 或明确版权归属），确保版权集中，以便未来维护许可证或提供商业双许可。

## 理由

- 阻止他人直接将 Ripple 修改后闭源分发或套壳销售。
- GPLv3 仍是 OSI 认可的开源许可，允许作者自行收费销售并保留社区协作可能。
- GPLv3 与当前依赖许可兼容；依赖继续使用宽松许可可降低合规与未来变更成本。
- 目前项目处于早期（0.1.0 发布准备阶段），此时切换对既有版本影响最小。

## 后果

- 已按 MIT OR Apache-2.0 发布的旧版本仍可被接收者按旧许可使用，许可证变更只对后续发布版本生效。
- 企业或商业场景采用时需要履行 GPLv3 的源码提供义务，采用门槛高于宽松许可。
- 如果项目引入外部贡献且未做 CLA，后续将难以再次切换许可证或提供商业双许可。
- 项目自身为 GPL-3.0-only，但第三方依赖仍按 ADR 0005 审计；`THIRD_PARTY_NOTICES.md` 与许可证扫描继续维护。
- `src/` 与 `src-tauri/` 源文件不强制逐个添加版权头；以根目录 `LICENSE`、README 与仓库提交记录为准。

## 未选择方案

- **保持 MIT OR Apache-2.0**：允许闭源分发与套壳商用，不满足核心诉求。
- **GPL-2.0-only**：与 Apache-2.0 等现有依赖不兼容。
- **AGPL-3.0-only**：本地桌面应用无需覆盖 SaaS，商业采用门槛更高，留待未来有在线服务时再评估。
- **PolyForm Noncommercial**：不是 OSI 开源，限制过多且与“开源”定位冲突。
