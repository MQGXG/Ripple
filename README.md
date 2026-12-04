# Ripple 观澜

> **观其澜，起于微。**
> 一个让阅读、思考与创造自然发生的地方。

本地优先（Local-first）的阅读与写作一体化 Windows 桌面应用。电子书阅读、资料管理、摘录批注、知识整理与长短文写作共享同一套本地资料库。

- 首发平台：Windows
- 数据形态：本地 SQLite + 应用托管文件
- 同步策略：V1 不实现云同步，仅预留接口

## V1 范围

| 模块 | 范围 |
|---|---|
| 书库 | 导入、列表、搜索、分类、元数据编辑、删除 |
| 阅读器 | EPUB、PDF、TXT、Markdown 基础阅读 |
| 阅读记录 | 阅读进度、最近阅读、书签 |
| 标注 | 高亮、批注、摘录 |
| 写作 | 富文本编辑、新建文档、自动保存、文档版本基础能力 |
| 知识整理 | 笔记、知识卡片、标签、引用 |
| 搜索 | 书籍、文档、笔记、摘录的统一搜索 |
| 数据管理 | 本地 SQLite、附件托管、备份与恢复 |
| 设置 | 阅读与编辑偏好、存储位置、基础应用设置 |

暂不纳入 V1：多设备云同步、账号系统、多人协作、在线书城、复杂 AI 对话、移动端、插件市场。这些能力通过服务接口和数据模型预留扩展点，不拖慢 V1 的本地核心体验。

## 技术栈

| 层级 | 技术 |
|---|---|
| 桌面容器 | Tauri 2 |
| 后端 | Rust |
| 前端框架 | Vue 3 + TypeScript |
| 构建 | Vite |
| 样式 | Tailwind CSS |
| UI 基础组件 | Reka UI |
| 状态管理 | Pinia |
| 富文本 | TipTap 3 |
| Markdown 编辑 | CodeMirror 6 |
| EPUB 阅读 | epub.js |
| PDF 阅读 | PDF.js |
| 数据库 | SQLite + SQLx |
| 数据校验 | Zod |
| 测试 | Vitest（前端）、cargo test（后端） |

## 文档索引

开发与维护请从 [AGENTS.md](AGENTS.md) 开始，它包含项目约定与文档路由。

| 文档 | 内容 |
|---|---|
| [docs/PRD.md](docs/PRD.md) | 产品定位、V1 范围、验收标准 |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | 分层架构总览与专题路由 |
| [docs/DATABASE.md](docs/DATABASE.md) | 表设计、PRAGMA、FTS |
| [docs/IPC_API.md](docs/IPC_API.md) | Tauri Commands 与 DTO |
| [docs/BACKEND.md](docs/BACKEND.md) | 后端服务设计 |
| [docs/FRONTEND.md](docs/FRONTEND.md) | 前端模块设计 |
| [docs/READER.md](docs/READER.md) | 阅读器设计 |
| [docs/WRITER.md](docs/WRITER.md) | 写作与富文本 |
| [docs/SEARCH.md](docs/SEARCH.md) | 搜索与中文分词 |
| [docs/STORAGE.md](docs/STORAGE.md) | 本地资料库与文件托管 |
| [docs/BACKUP.md](docs/BACKUP.md) | 备份与恢复 |
| [docs/SECURITY.md](docs/SECURITY.md) | 安全、可靠性与性能 |
| [docs/TESTING.md](docs/TESTING.md) | 测试策略 |
| [docs/ROADMAP.md](docs/ROADMAP.md) | 里程碑与实施顺序 |
| [docs/RISKS.md](docs/RISKS.md) | 技术风险与应对 |
| [docs/ACCEPTANCE.md](docs/ACCEPTANCE.md) | V1 验收清单 |
| [docs/BRAND.md](docs/BRAND.md) | 品牌与命名体系 |
| [docs/UI_GUIDELINES.md](docs/UI_GUIDELINES.md) | 界面规范与设计 token |
| [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md) | 依赖台账、许可证、选型结论 |
| [docs/SPIKES.md](docs/SPIKES.md) | 技术验证项与通过标准 |
| [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) | 第三方软件声明（发布用） |
| [docs/source/RIPPLE_BLUEPRINT_V1.0.md](docs/source/RIPPLE_BLUEPRINT_V1.0.md) | 立项原始蓝图（归档，供溯源） |

## 快速开始

环境要求：Node 20+、pnpm 10+、Rust 1.77+、Visual Studio C++ 生成工具。

```powershell
pnpm install
pnpm tauri dev
```

当前已完成 M0.1–M0.4 骨架：Vue 3 + Router + Pinia + Tailwind 4 接入，SQLite 连接池与初始 migration 自动执行，资料库目录与文件存储服务就绪，DTO / events / tasks / asset 协议分层到位，`system_get_app_info`、`system_get_storage_info`、`books_list`、`tasks_list` 四个 IPC 可运行。

## 许可证

待定。
