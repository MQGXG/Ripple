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
| 阅读器 | EPUB、PDF、TXT、Markdown、Word（.docx）基础阅读 |
| 阅读记录 | 阅读进度、最近阅读、书签 |
| 标注 | 高亮、批注、摘录 |
| 写作 | 富文本编辑、新建文档、自动保存、文档版本基础能力 |
| 知识整理 | 笔记、摘录、标签与引用；知识卡片与通用关系不在 V1 范围，表结构保留为后续扩展点（见 [ADR 0012](docs/ADR/0012-knowledge-cards-deferred.md)） |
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
| 状态管理 | Pinia（已接入，readerStore 已实现） |
| UI 基础组件 | 共享组件（`src/components/ui/`），未引入 Reka UI |
| 富文本 | TipTap 3.35（已接入） |
| Markdown 编辑 | 富文本 TipTap 3.35；源码模式延后，未引入 CodeMirror 6 |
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
| [docs/CURRENT_STATE.md](docs/CURRENT_STATE.md) | 当前进度、已知技术债、验证基线（AI / 开发者必读） |
| [docs/PLATFORM.md](docs/PLATFORM.md) | 平台支持边界与跨平台扩展原则 |
| [docs/ROADMAP.md](docs/ROADMAP.md) | 里程碑与实施顺序 |
| [docs/RISKS.md](docs/RISKS.md) | 技术风险与应对 |
| [docs/ACCEPTANCE.md](docs/ACCEPTANCE.md) | V1 验收清单 |
| [docs/RELEASE.md](docs/RELEASE.md) | 发布准备、安装包与手动冒烟清单 |
| [docs/BRAND.md](docs/BRAND.md) | 品牌与命名体系 |
| [docs/UI_GUIDELINES.md](docs/UI_GUIDELINES.md) | 界面规范与设计 token |
| [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md) | 依赖台账、许可证、选型结论 |
| [docs/SPIKES.md](docs/SPIKES.md) | 技术验证项与通过标准 |
| [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) | 第三方软件声明（发布用） |
| [docs/source/RIPPLE_BLUEPRINT_V1.0.md](docs/source/RIPPLE_BLUEPRINT_V1.0.md) | 立项原始蓝图（归档，供溯源） |

## 快速开始

### 环境要求

| 依赖 | 要求 |
|---|---|
| 操作系统 | Windows 10/11 |
| Node.js | 20+ |
| pnpm | 10+ |
| Rust | 1.94+，使用 MSVC toolchain |
| Visual Studio | C++ 生成工具与 Windows SDK |
| WebView2 | Windows 11 自带；Windows 10 需安装 |

首次配置可参考：

```powershell
winget install Rustlang.Rustup
rustup default stable-x86_64-pc-windows-msvc
winget install Microsoft.VisualStudio.2022.BuildTools
winget install Microsoft.EdgeWebView2Runtime
corepack enable
```

Visual Studio Build Tools 安装时需勾选 **Desktop development with C++** 和 Windows SDK。

### 安装依赖

```powershell
pnpm install
```

### 开发运行

完整桌面应用（推荐）：

```powershell
pnpm tauri dev
```

该命令会启动 Vite（`http://localhost:1420`）、编译 Rust 后端并打开 **Ripple 观澜** 窗口。首次运行需要从零编译 Tauri / SQLx 依赖，可能耗时 5–15 分钟；后续启动会明显加快。

仅调试前端：

```powershell
pnpm dev
```

浏览器打开 `http://localhost:1420`。此模式没有 Tauri 运行时，`invoke` 相关 IPC 会失败，页面出现错误提示属于正常现象。

应用数据默认写入：

```text
%APPDATA%\app.guanlan.ripple\
```

### 质量检查

提交前运行：

```powershell
pnpm typecheck
pnpm lint
pnpm test
pnpm build
pnpm check:theme
pnpm check:structure
pnpm check:layers

cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

### 构建安装包

```powershell
pnpm tauri build
```

Windows 安装包输出到 `src-tauri/target/release/bundle/`。首次打包同样需要较长时间。

### 常见问题

- **卡在 `Blocking waiting for file lock on package cache`**：关闭 VS Code / rust-analyzer 或其他正在运行的 Cargo 任务后重试；确认无活跃编译时，可结束残留的 `cargo` / `rustup` 进程。
- **端口 1420 被占用**：Vite 使用 `strictPort: true`，先释放端口，或同时修改 `vite.config.ts` 的 `server.port` 与 `src-tauri/tauri.conf.json` 的 `build.devUrl`。
- **`link.exe` 找不到或 MSVC 链接失败**：确认已安装 Visual Studio C++ 生成工具与 Windows SDK。
- **窗口白屏**：确认 `pnpm tauri dev` 正在运行，且 `http://localhost:1420` 可访问；不要直接打开 `index.html`。
- **页面提示 IPC 错误**：确认使用的是 `pnpm tauri dev`，而不是浏览器中的 `pnpm dev`。

### 当前进度

当前已完成 M0–M3 主体；M4 写作主链路（作品、章节、版本、图片、回收站、备忘录、角色、伏笔与分类大纲）已实现，W3 树形大纲 / 脑图、W4 剧本与 W5 增强包未开始；M5 的全局搜索与备份恢复已实现，加密 / 增量备份、单章快照恢复 UI 待完成；1.0.0 已进入发布准备，Windows 安装包构建已配置，安装 / 升级 / 卸载验证与系统级手动冒烟尚未完成。准确状态、已知技术债与验证基线见 [docs/CURRENT_STATE.md](docs/CURRENT_STATE.md)，各里程碑详细状态见 [docs/ROADMAP.md](docs/ROADMAP.md)，发布步骤见 [docs/RELEASE.md](docs/RELEASE.md)，可运行 IPC 命令清单见 [docs/IPC_API.md](docs/IPC_API.md)，平台边界见 [docs/PLATFORM.md](docs/PLATFORM.md)。

## 许可证

本项目采用 **GPL-3.0-only**（GNU General Public License v3.0，仅此版本）。

Copyright (C) 2026 Ripple 观澜 (https://github.com/MQGXG/Ripple)

你可以自由使用、修改、再分发和收费销售本项目，但对外分发本项目或其衍生作品时，必须遵守 GPLv3，向接收者提供对应源码并保留版权与许可声明；不允许闭源分发。详见 [LICENSE](LICENSE) 与 [ADR 0016](docs/ADR/0016-license-policy-gpl.md)。

> 说明：这是 OSI 认可的开源许可证。GPL-3.0-only 不约束仅通过网络服务使用的情形。第三方依赖的许可证与声明见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。
