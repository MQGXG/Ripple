# 系统架构

> 状态：V1.0 基线
> 读者：开发、维护者、AI 助手
> 上游：[PRD.md](PRD.md)
> 下游：各专题文档（见文末路由）

本文档只描述系统分层、模块边界与跨层约束。具体实现细节见各专题文档。

## 1. 分层结构

```text
┌───────────────────────────────────────────────┐
│                  Vue 3 UI                     │
│ Pages / Components / Pinia / Composables      │
└───────────────────────┬───────────────────────┘
                        │ typed IPC
┌───────────────────────▼───────────────────────┐
│               Tauri Commands                  │
│ 参数校验 / DTO 转换 / 权限边界 / 错误映射       │
└───────────────────────┬───────────────────────┘
                        │
┌───────────────────────▼───────────────────────┐
│              Application Services             │
│ BookService / ReaderService / WriterService   │
│ SearchService / BackupService / Knowledge...  │
└───────────────────────┬───────────────────────┘
                        │
┌───────────────────────▼───────────────────────┐
│                 Domain Layer                   │
│ Entities / Value Objects / Domain Rules       │
└───────────────────────┬───────────────────────┘
                        │
┌───────────────────────▼───────────────────────┐
│              Infrastructure                   │
│ SQLite Repositories / File Storage / Parsers  │
└───────────────────────┬───────────────────────┘
                        │
┌───────────────────────▼───────────────────────┐
│            SQLite + Managed Files              │
└───────────────────────────────────────────────┘
```

## 2. 各层职责

### 前端 UI 层

- 页面展示与交互。
- 表单状态、临时编辑状态和视图状态管理。
- 调用前端 service，不直接在页面中散落 `invoke`。
- 不承载文件导入、数据库事务等核心业务逻辑。

详见 [FRONTEND.md](FRONTEND.md)。

### Tauri Commands 层

- 前端与 Rust 的 IPC 边界。
- 接收参数、校验输入、调用 application service。
- 将内部错误映射为稳定的前端错误结构。
- 不在 command 中堆积业务流程和 SQL。

详见 [IPC_API.md](IPC_API.md)。

### Application 层

- 编排业务用例。
- 管理事务边界。
- 协调 repository、文件存储和解析器。
- 实现导入、删除、备份、恢复等跨资源操作。

详见 [BACKEND.md](BACKEND.md)。

### Domain 层

- 定义核心实体、值对象和业务规则。
- 不依赖 Vue、Tauri、SQLx 等基础设施。
- 保持业务规则可单元测试。

### Infrastructure 层

- SQLite repository 实现。
- 文件系统存储实现。
- EPUB、PDF、文本解析器适配。
- 搜索索引与备份文件实现。

详见 [STORAGE.md](STORAGE.md)、[DATABASE.md](DATABASE.md)、[SEARCH.md](SEARCH.md)。

## 3. 关键架构约束

- 一个方法只负责一个清晰职责；复杂流程由 application service 编排。
- Command 只负责 IPC 适配，不直接拼接复杂 SQL。
- 页面不直接访问数据库或文件系统。
- Repository 负责数据持久化，不负责决定业务策略。
- 文件系统操作与数据库事务无法天然构成一个原子事务，必须设计补偿与清理流程。
- 富文本编辑器库必须包在 `EditorAdapter` 后；页面与业务层不直接依赖 TipTap API。
- 文档图片属于资料库托管资源：内容 JSON 只存相对路径，元数据写 `document_assets`，物理文件清理失败写 `pending_cleanup`。
- 同步功能未来通过接口接入，不在 V1 中提前实现复杂同步逻辑。
- 修 bug 先复现并定位根因，不在症状处叠加特判或兜底；尝试方案与失效兜底在根因修复时一并删除，每个问题只留一条实现路径。
- 兜底只用于外部不可控失败，并配套错误处理与测试；兼容只覆盖持久化数据、公开 IPC 契约与导出/备份格式，旧数据优先一次性迁移后移除兼容分支。详见 [AGENTS.md](../AGENTS.md) 的「根因、兜底与兼容红线」。

## 3.1 请求与事件的流转

命令调用：

```text
前端 service → invoke → command（DTO 校验/转换）
             → application service
             → repository / file storage
             → SQLite / 文件系统
```

事件：

```text
application service → TaskRegistry 更新 → Tauri emit
                    → 前端 listen → 更新 Store
```

边界规则：

- DTO 只属于 IPC 边界，不进入 domain。
- domain 不依赖 SQLx、Tauri、DTO。
- application 可以编排 repository、文件存储和任务注册表。
- infrastructure 提供实现，不反向依赖 application。
- command 只做参数校验、DTO 转换与错误映射。

## 4. 工程目录

```text
Ripple/
├─ docs/                    设计与规范
├─ public/icons/            静态资源
├─ src/                     前端
│  ├─ app/                  App 入口、路由
│  ├─ assets/               前端静态资源
│  ├─ components/ui/        共享 UI 组件（其余 layout / editor / reader / common 为规划）
│  ├─ features/             业务模块（已实现：library / reader / search / settings / writer / stats / tasks / zhiwei；备份能力在 settings 内）
│  ├─ pages/                顶层页面（如 NotFoundPage；HomePage 位于 features/library/pages）
│  ├─ services/ipc/         IPC 封装（平台能力在 src/platform/）
│  ├─ styles/               Tailwind 与全局样式
│  ├─ theme/                主题、皮肤与配色计算
│  ├─ types/                前端类型
│  ├─ utils/                纯函数工具
│  ├─ stores/               根级 Pinia store（尚未创建；当前 store 在 features 内）
│  └─ composables/          根级组合式函数（已落地 useDragSort；其余在 app / features 内）
├─ src-tauri/               Rust 后端
│  ├─ capabilities/         Tauri 权限
│  ├─ migrations/           SQL migration
│  └─ src/
│     ├─ app/               state / setup
│     ├─ commands/          IPC 命令（薄适配）
│     ├─ dto/               命令入参与返回结构
│     ├─ events/            Tauri 事件名与 payload
│     ├─ domain/            领域模型
│     ├─ application/       用例服务（books / tasks / …）
│     ├─ infrastructure/    数据库 / 文件 / 协议 / 解析 / 搜索
│     └─ error/             错误类型
├─ tests/                   frontend / integration
├─ scripts/                 质量守卫脚本（check:theme、check:structure）
├─ package.json
├─ tsconfig.json
└─ vite.config.ts
```

## 5. 专题路由

| 领域 | 文档 |
|---|---|
| 本地资料库与文件托管 | [STORAGE.md](STORAGE.md) |
| 数据库设计 | [DATABASE.md](DATABASE.md) |
| 后端服务 | [BACKEND.md](BACKEND.md) |
| IPC 接口 | [IPC_API.md](IPC_API.md) |
| 前端模块 | [FRONTEND.md](FRONTEND.md) |
| 阅读器 | [READER.md](READER.md) |
| 写作 | [WRITER.md](WRITER.md) |
| 搜索 | [SEARCH.md](SEARCH.md) |
| 备份恢复 | [BACKUP.md](BACKUP.md) |
| 安全与性能 | [SECURITY.md](SECURITY.md) |
| 测试 | [TESTING.md](TESTING.md) |

## 6. 架构结论

本项目采用 **Tauri 2 + Vue 3 + TypeScript + Rust + SQLite** 作为 V1 技术基础。

核心原则：

- 前端负责交互，Rust 负责核心业务与本地资源管理。
- 阅读、写作和知识整理共享同一套本地资料库。
- 书籍和附件由应用托管，数据库保存相对路径与元数据。
- TipTap JSON 是富文本内容的主要存储格式，Markdown 提供兼容能力。
- SQLite 负责本地结构化数据，FTS5 负责搜索索引，并针对中文分词单独设计。
- 所有业务通过清晰的 service / repository 边界组织。
- V1 聚焦单机、可靠、可恢复的完整工作流；同步和 AI 能力只预留扩展点。

最重要的交付标准不是功能数量，而是阅读、摘录、整理、写作、搜索和备份这条本地工作流稳定、连贯且可恢复。
