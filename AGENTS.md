# Ripple 观澜 项目约定

本文档只写**路由与红线**，不写教程。细节按需查阅对应文档。

> AI / Agent 开始任务前，先读 [docs/CURRENT_STATE.md](docs/CURRENT_STATE.md) 与 [docs/PLATFORM.md](docs/PLATFORM.md)。

## 文档路由（按需阅读）

| 需求 | 入口文档 |
|---|---|
| 产品定位、V1 范围、验收标准 | [docs/PRD.md](docs/PRD.md)、[docs/ACCEPTANCE.md](docs/ACCEPTANCE.md) |
| 系统分层、模块边界 | [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) |
| 本地资料库、文件托管、去重 | [docs/STORAGE.md](docs/STORAGE.md) |
| 数据库、migration、FTS | [docs/DATABASE.md](docs/DATABASE.md) |
| 后端服务与业务流程 | [docs/BACKEND.md](docs/BACKEND.md) |
| IPC 命令、DTO、错误结构 | [docs/IPC_API.md](docs/IPC_API.md) |
| 前端页面、Store、自动保存 | [docs/FRONTEND.md](docs/FRONTEND.md) |
| 阅读器（EPUB / PDF / TXT / MD） | [docs/READER.md](docs/READER.md) |
| 阅读器范围、优先级与取舍 | [docs/READER_SCOPE.md](docs/READER_SCOPE.md) |
| 写作与 Markdown 兼容 | [docs/WRITER.md](docs/WRITER.md) |
| 搜索与中文分词 | [docs/SEARCH.md](docs/SEARCH.md) |
| 备份与恢复 | [docs/BACKUP.md](docs/BACKUP.md) |
| 安全、可靠性、性能 | [docs/SECURITY.md](docs/SECURITY.md) |
| 测试策略 | [docs/TESTING.md](docs/TESTING.md) |
| 当前进度、已知技术债、验证基线 | [docs/CURRENT_STATE.md](docs/CURRENT_STATE.md) |
| 平台支持边界、桌面专属能力、跨平台扩展 | [docs/PLATFORM.md](docs/PLATFORM.md) |
| 里程碑与实施顺序 | [docs/ROADMAP.md](docs/ROADMAP.md) |
| 技术风险 | [docs/RISKS.md](docs/RISKS.md) |
| 品牌、命名、视觉方向 | [docs/BRAND.md](docs/BRAND.md) |
| 界面规范与设计 token | [docs/UI_GUIDELINES.md](docs/UI_GUIDELINES.md) |
| 架构决策记录 | [docs/ADR/](docs/ADR/) |
| 依赖台账、许可证、选型结论 | [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md) |
| 参考项目、许可证边界与阅读器对照 | [docs/REFERENCES.md](docs/REFERENCES.md) |
| 技术验证项（spike） | [docs/SPIKES.md](docs/SPIKES.md) |
| 立项原始蓝图（归档，供溯源） | [docs/source/RIPPLE_BLUEPRINT_V1.0.md](docs/source/RIPPLE_BLUEPRINT_V1.0.md) |

## 已确认的技术决策

| 决策项 | 决策 |
|---|---|
| 核心模式 | 阅读与写作一体化 |
| 目标用户 | 通用用户 |
| 首发平台 | Windows |
| 书籍存储 | Managed（导入时复制到资料库） |
| 编辑器模式 | 富文本为主，兼容 Markdown |
| 数据同步 | V1 纯本地，架构预留 |
| 数据库 | SQLite |
| 桌面框架 | Tauri 2 |

改变以上任一决策，必须新增 ADR，不得在代码或文档中静默偏离。

## 架构约束

- 前端只负责交互与视图状态，不承载文件导入、数据库事务等核心业务。
- Tauri command 只做 IPC 适配：参数校验、DTO 转换、错误映射；不堆积业务流程与 SQL。
- 业务编排放 `application` 层，领域规则放 `domain` 层，持久化放 `infrastructure` 层。
- `domain` 不依赖 Vue、Tauri、SQLx。
- 一个方法只做一件事；复杂流程由 application service 编排多个小服务。
- 文件系统操作与数据库事务无法原子化，必须设计临时状态、补偿动作或待处理任务。
- 数据结构按实体独立：每个实体拥有明确的字段、约束与生命周期，禁止为“复用”把多个实体合并成 `kind` 万能表或堆入大量可空列。
- 实体之间的关联必须通过关联表表达（标签、关系、引用、附件等多态表），不写进实体表的自由字段；多态目标的存在性、归属与外键由 application 层校验。
- 复用只发生在方法、组件、适配器与基础设施层；共享行为可以抽象，共享实体数据结构不行。

## 功能边界（V1）

- 本体只做核心：书库、阅读、标注、摘录、写作、知识整理、搜索、备份、设置。
- 云同步、AI 对话、插件市场、移动端只预留接口，不实现。
- 修 bug 找根因：先写可复现的测试，再改实现；同类入口一并检查，不在症状处加特判。

## 安全与数据边界

- Tauri capability 只开放必要权限，不允许前端任意读取整个磁盘。
- 所有托管文件路径必须规范化，并限制在资料库目录内，防止路径穿越。
- IPC 命令必须校验路径、文件大小、字符串长度和 ID 格式。
- 导入文件按不可信输入处理，不执行文件内脚本。
- 不把用户文档内容或资料写入调试日志。
- 数据库迁移前必须有备份或可恢复策略；新增字段必须走 migration，不直接改旧 migration。
- 备份必须使用 SQLite 安全备份方式；WAL 状态下不能只复制主数据库文件。

## 依赖与许可证

- 项目自身代码采用 GPL-3.0-only（见 [ADR 0016](docs/ADR/0016-license-policy-gpl.md)）。
- 新增第三方依赖前更新 [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md)，并确认许可证允许闭源商用且兼容 GPL-3.0-only。
- 第三方依赖禁止引入 GPL / AGPL；禁止使用 TipTap Pro 扩展与 Tailwind Plus。
- 字体只用 SIL OFL 或系统字体，不打包微软雅黑等商业字体。
- 高风险库必须包在适配层后面：ReaderAdapter、EditorAdapter、SearchAdapter、BackupTarget、StorageProvider。
- 发版前生成 `THIRD_PARTY_NOTICES.txt`；传递依赖发现禁用许可证时阻断发布。
- 选型争议用限时 spike 验证，不靠偏好拍板，见 [docs/SPIKES.md](docs/SPIKES.md)。

## 编码规范

- 文本文件一律 UTF-8。
- Rust 类型与函数遵循 Rust 命名惯例；函数 snake_case，类型 PascalCase。
- TypeScript 变量与函数 camelCase；Vue 组件 PascalCase。
- IPC 命令 snake_case；数据库表与字段 snake_case。
- ID 字段统一 `id`，外键 `<entity>_id`。
- Rust 侧序列化统一 `camelCase`（`#[serde(rename_all = "camelCase")]`），不让前端手写字段映射。
- 提交前运行 `cargo fmt`、`cargo clippy`、`pnpm lint`、`pnpm typecheck`、`pnpm build`、`pnpm check:theme`、`pnpm check:structure`、`pnpm check:layers` 与相关测试。

## 界面规范

- 颜色、圆角、阴影只取 `docs/UI_GUIDELINES.md` 定义的 token，不写死色值。
- 所有新页面、新组件必须同时适配浅色、深色和预设皮肤；颜色只用语义 token 与 `src/components/ui/` 共享组件，禁止页面级写死背景、文字、边框或状态色。
- 新页面提交前至少检查浅色、深色和一套皮肤，并运行 `pnpm check:theme` 与 `pnpm build`。
- 新增阅读格式或阅读表面时，必须同时处理应用外壳、iframe/canvas 与正文的主题，不能只改外层。
- 四种产品模式（观澜 / 无邪 / 知微 / 游艺）共用一套导航，不各自为政。
- 在 100%、125%、150%、175% 缩放下检查实际像素。
- 动效只用于解释状态，不持续吸引注意力。

## 工作区整洁

- 构建产物放 `build/`，打包产物放 `dist/<任务名>/`。
- 临时脚本、探针、日志放 `build/<任务名>/`，任务结束自行清理。
- 验证证据放 `docs/validation/<任务名>/`，单目录 ≤ 5 MB，单图 ≤ 300 KB；原始截图包与录屏不入库。
- `docs/` 下只维护现行有效文档；历史设计由 Git 保存，不写按日期的排障日记。

## 每次新增功能的检查清单

1. 是否需要新增或修改 migration。
2. 是否需要更新 Rust domain 类型。
3. 是否需要更新 repository。
4. 是否需要更新 application service。
5. 是否需要更新 Tauri command 与 DTO。
6. 是否需要更新 TypeScript 类型与前端 service。
7. 是否需要更新 Store、页面与组件。
8. 是否需要补充测试与文档。

## AI / Agent 开发硬规则（必读）

### 开始任务前

- 按顺序阅读：`AGENTS.md` → [CURRENT_STATE.md](docs/CURRENT_STATE.md) → [ARCHITECTURE.md](docs/ARCHITECTURE.md) → 相关专题文档 → 目标代码与测试。
- 先说明影响面、计划修改的文件和验证方式，再改代码。
- 代码、migration、测试是事实来源；文档可能滞后。发现文档与代码不一致，先指出并更新文档，不能照过时文档改代码。
- “规划中 / 后续 / 待接入”不等于已实现。判断功能是否存在，以 `src-tauri/src/lib.rs`、`src/services/ipc/commands.ts`、`migrations/`、`src/features/` 实际代码为准。
- 不确定的 API、命令名、依赖版本、平台能力，先查代码或官方文档，或直接询问；禁止虚构。

### 当前阶段与平台边界

- 当前只支持 Windows 桌面，V1 不做 macOS / Linux / Web / iOS / Android / 服务端。
- 不要声称“已支持多端”。跨平台改造必须先讨论并记录方案，见 [PLATFORM.md](docs/PLATFORM.md)。
- 多窗口、伴读窗、全局快捷键是桌面增强能力，不得写进核心业务假设。
- M4 写作主链路与 W1–W3 第一期、M5 全局搜索 / 备份恢复已实现；不要写成已全部完成。剩余 W3 树形大纲 / 脑图、W4 剧本、W5 增强包、M5 加密 / 增量备份与单章快照恢复 UI，以及系统真机冒烟与安装包安装 / 升级 / 卸载验证，见 [CURRENT_STATE.md](docs/CURRENT_STATE.md)。

### 架构红线

- 依赖方向：UI → Tauri Command → Application → Domain / Infrastructure，禁止反向依赖。
- `domain` 不依赖 Vue、Tauri、SQLx。
- `application` 不依赖 Tauri。
- `commands` 只做参数校验、DTO 转换、错误映射；不写 SQL、不直接操作 Repository。
- SQL 只出现在 `infrastructure/database/repositories/`。
- 页面统一走 feature service / `services/ipc`，不直接拼 command 字符串。
- 改变已确认决策必须先新增 ADR，不得静默偏离。
- 禁止为“复用”合并实体表或引入 `kind` 万能表；实体按域独立建模，关联走关联表并在 application 层校验。

### 实现与修改纪律

- 禁止用伪代码、占位实现、空函数冒充“已完成”；未实现必须明确标注。
- 不一次性生成巨型文件；新增代码先找同类实现，遵循现有命名和模式。
- 不擅自新增依赖、升级框架、改数据库 schema、改公开 IPC 契约。
- 修改范围最小化；不顺手格式化或重构无关代码；不删除未知文件或用户未提交的改动。
- 保留原有注释代码；重构前确认行为完全一致；修改处标明原因和位置。
- 新增字段必须新增 migration，不修改旧 migration。
- 内部代码不保留仅为向后兼容的废弃入口、别名、重载或双写分支；重构时在同一改动范围内直接替换并清理调用方与死代码。
- 兼容性只对持久化数据、公开 IPC 契约与导出/备份格式负责；数据兼容走 migration，不用长期代码补丁兜底。
- 抽象至少要有两个真实使用场景；不为假设中的复用预先造框架或堆叠可选参数，清晰优先于过度通用。

### 根因、兜底与兼容红线（开发者与 Agent 通用）

- 修 bug 先复现并定位根因，再改实现；禁止在症状处叠加特判、重试、延时、强制滚动位置等兜底。根因未确认前不得把尝试方案留在代码里充当“已完成”。
- 每个问题只保留一条实现路径；尝试过的方案、失效的兜底、临时开关必须在根因修复的同一改动内删除并清理死代码。
- 兜底只允许用于外部环境或第三方依赖确实不可控的失败（例如位置表生成失败、存储清理失败），且要有明确的错误处理、注释与测试；不得用来掩盖本项目自身的逻辑缺陷。
- 不写没有复现证据的防御代码（如“某些版本可能不生效”的重复设置、二次补偿）；有证据的先在验证记录中写明触发条件，再决定是否保留。
- 兼容只覆盖持久化数据、公开 IPC 契约与导出/备份格式；旧数据优先做成一次性迁移并写回新格式，迁移完成后删除旧的兼容分支，不在热路径长期堆叠旧字段判断。
- 临时调试代码（`window` 调试挂载、`console.log`、探针脚本、临时截图/数据）在交付前清理。
- 依赖第三方库内部机制的修复，注释必须写清机制与原因，并补充回归测试。

### 数据与安全

- 所有托管路径必须规范化并限制在资料库内。
- 导入文件按不可信输入处理，不执行文件内脚本。
- 不把用户文档内容写入日志。
- 备份必须使用 SQLite 安全备份方式；WAL 下不能只复制主数据库文件。
- capability 只开放必要权限，不新增任意文件系统访问。

### UI 与验证

- 颜色只用语义 token；新页面检查浅色、深色、至少一套皮肤；运行 `pnpm check:theme`。
- 功能验证必须用 `pnpm tauri dev`，不能只用 `pnpm dev` 浏览器模式。浏览器模式下 IPC 失败是预期现象。
- 完成前运行并报告：`pnpm typecheck`、`pnpm lint`、`pnpm test`、`pnpm build`、`pnpm check:theme`、`pnpm check:structure`、`pnpm check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`。
- 没有实际运行验证，不得说“已完成 / 已修复 / 测试通过”。
- 不得删除、跳过、弱化测试来让测试变绿。
- 阅读器、窗口、主题、平台相关改动必须手动冒烟；自动化测试不能替代 WebView 真机验证。

### 交付格式

- 每次交付说明：修改文件、行为变化、验证命令与结果、遗留问题、需要人工确认的点。
- 不自动 `git commit` / `git push`，除非用户明确要求。

## 实施顺序

工程骨架 → 本地资料库 → 书籍导入 → 阅读器 → 阅读标注 → 写作系统 → 知识整理 → 搜索 → 备份恢复 → 发布打磨。

不要一开始同时铺开所有功能。详见 [docs/ROADMAP.md](docs/ROADMAP.md)。
