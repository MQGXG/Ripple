# Ripple 观澜 项目约定

本文档只写**路由与红线**，不写教程。细节按需查阅对应文档。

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

- 新增依赖前更新 [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md)，并确认许可证允许闭源商用。
- 禁止引入 GPL / AGPL；禁止使用 TipTap Pro 扩展与 Tailwind Plus。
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
- 提交前运行 `cargo fmt`、`cargo clippy`、`pnpm lint`、`pnpm typecheck`、`pnpm build`、`pnpm check:theme` 与相关测试。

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

## AI 协作约定

- 先读现有目录和相关模块，再改代码。
- 不擅自改变已确认的架构决策。
- 不一次性生成不可维护的巨型文件。
- 不把 SQL、文件 IO 和业务编排全部写进 Tauri command。
- 不用伪代码冒充已实现的功能。
- 每完成一个模块，运行格式化、类型检查和相关测试。
- 对无法确认的 API 或依赖版本先核实，不虚构方法名。
- 每次提交说明修改文件、行为变化、测试结果和遗留问题。

## 实施顺序

工程骨架 → 本地资料库 → 书籍导入 → 阅读器 → 阅读标注 → 写作系统 → 知识整理 → 搜索 → 备份恢复 → 发布打磨。

不要一开始同时铺开所有功能。详见 [docs/ROADMAP.md](docs/ROADMAP.md)。
