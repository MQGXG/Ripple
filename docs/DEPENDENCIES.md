# 依赖台账与选型结论

> 状态：V1.0 基线
> 读者：全体开发
> 上游：[ARCHITECTURE.md](ARCHITECTURE.md)
> 下游：[ADR/0005-dependency-policy.md](ADR/0005-dependency-policy.md)、[SPIKES.md](SPIKES.md)

本文件记录项目直接使用的库与包，以及它们的用途、许可证、商用结论、可维护性评估和替换成本。

新增依赖前先看[新增依赖检查清单](#八新增依赖检查清单)；许可证红线见 [ADR 0005](ADR/0005-dependency-policy.md)。

## 1. 使用原则

- 能不加就不加。每个包都要能说出「哪个功能依赖它」。
- 优先官方维护、最近半年有 release、issue 有人回的库。
- 许可证必须允许闭源商用；禁止 GPL / AGPL。
- 核心层锁主版本；0.x 的库（如 SQLx）用精确版本。
- 高风险库必须包在适配层后面，不让业务代码直接依赖。
- 不为「以后可能用到」提前引入，尤其是同步、CRDT、AI 相关。

## 2. 许可证与商用结论

| 许可证 | 含义 | 本项目可用 |
|---|---|---|
| MIT | 保留版权声明即可 | 是 |
| Apache-2.0 | 保留版权声明与 NOTICE，含专利授权 | 是 |
| BSD-2/3-Clause | 保留版权声明 | 是 |
| ISC | 等同 MIT，更简短 | 是 |
| SIL OFL 1.1 | 字体专用，可嵌入、可商用 | 是 |
| Public Domain | 无限制 | 是 |
| GPL / AGPL | 传染性 | **禁止** |
| 商业授权 | 需付费 | 默认不用 |

## 3. 前端依赖

| 包 | 主版本 | 用途 | 许可证 | 商用 | 选型结论 |
|---|---|---|---|---|---|
| `vue` | ^3.5 | 框架 | MIT | ✅ | 保留 |
| `vue-router` | ^4 | 路由 | MIT | ✅ | 保留 |
| `pinia` | ^3 | 状态管理 | MIT | ✅ | 保留 |
| `@tauri-apps/api` | ^2 | IPC、事件、路径 | MIT OR Apache-2.0 | ✅ | 保留 |
| `@tauri-apps/plugin-dialog` | ^2 | 选择导入文件 | MIT OR Apache-2.0 | ✅ | 保留，M2.1 导入使用 |
| `@tauri-apps/plugin-global-shortcut` | ^2 | 伴读窗全局热键 | MIT OR Apache-2.0 | ✅ | 保留，`Ctrl+Alt+R` 显示 / 隐藏伴读窗 |
| `tailwindcss` | ^4 | 样式 | MIT | ✅ | 保留（见 5.2） |
| `@tailwindcss/vite` | ^4 | Tailwind v4 Vite 插件 | MIT | ✅ | 保留 |
| `reka-ui` | ^2 | 无样式可访问组件 | MIT | ✅ | 保留 |
| `lucide-vue-next` | 最新 | 线性图标 | ISC | ✅ | 保留 |
| `@vueuse/core` | ^13 | 组合式工具 | MIT | ✅ | 可选 |
| `zod` | ^4 | IPC 与表单校验 | MIT | ✅ | 保留 |
| `@tiptap/vue-3` | ^3.35 | 富文本编辑器 | MIT | ✅ | 已安装 3.35.2，M4 接入 |
| `@tiptap/starter-kit` | ^3.35 | 基础节点，已含 Link / Underline / UndoRedo | MIT | ✅ | 已安装 3.35.2 |
| `@tiptap/pm` | ^3.35 | ProseMirror 依赖 | MIT | ✅ | 已安装 3.35.2 |
| `@tiptap/extension-image` | ^3.35 | 图片 | MIT | ✅ | 已安装 3.35.2 |
| `@tiptap/extension-table` | ^3.35 | 基础表格（含行列 / 表头与 GFM Markdown 支持） | MIT | ✅ | 已安装 3.35.2 |
| `@tiptap/extension-placeholder` | ^3.35 | 空文档占位 | MIT | ✅ | 已安装 3.35.2 |
| `@tiptap/markdown` | ^3.35 | Markdown ↔ TipTap JSON | MIT | ✅ | 已安装 3.35.2；Beta，S0-2 正式样本验证待做 |
| `epubjs` | 0.3.93 | EPUB 渲染 | BSD-2-Clause | ✅ | 保留，S1-1 验证、S1-3 协议加载、M2.2 阅读器接入，包 `ReaderAdapter` |
| `pdfjs-dist` | ^5.7 | PDF 渲染 | Apache-2.0 | ✅ | 保留，S1-3 协议验证、M2.4 阅读器接入，保留 NOTICE |
| `codemirror` | ^6 | Markdown 源码模式 | MIT | ✅ | V1 不安装；源码模式延后 |
| `@codemirror/lang-markdown` | ^6 | Markdown 语法 | MIT | ✅ | V1 不安装；源码模式延后 |
| `@codemirror/language-data` | ^6 | 代码块语言高亮 | MIT | ✅ | 可选；V1 不安装 |

M4 依赖结论：

- TipTap 3 `StarterKit` 已包含 Link、Underline、UndoRedo，**不单独安装** `@tiptap/extension-link`、`@tiptap/extension-underline`。
- V1 不启用 `@tiptap/extension-text-align`、`@tiptap/extension-highlight`、`@tiptap/extension-character-count`。
- `@tiptap/markdown` 是 Beta；基础转换与测试已接入，但 S0-2 的 20 个真实样本尚未完成，不能把 Markdown 往返写成完全无损。若不达标，回退 `tiptap-markdown`（MIT）或自写 serializer。
- `@tiptap/markdown` 使用 MarkedJS（MIT）作为解析器；发版前用 `license-checker` 核对传递依赖，并更新 `THIRD_PARTY_NOTICES`。
- TipTap 包已安装；CodeMirror 仍未安装，源码模式延后。

### 前端开发依赖

| 包 | 主版本 | 用途 | 许可证 | 商用 |
|---|---|---|---|---|
| `vite` | ^7 | 构建 | MIT | ✅ |
| `@vitejs/plugin-vue` | ^6 | Vue 支持 | MIT | ✅ |
| `typescript` | ~5.9 | 类型 | Apache-2.0 | ✅ |
| `vue-tsc` | ^3 | 类型检查 | MIT | ✅ |
| `@tauri-apps/cli` | ^2 | Tauri CLI | MIT OR Apache-2.0 | ✅ |
| `vitest` | ^3 | 单元测试 | MIT | ✅ |
| `@vue/test-utils` | ^2 | 组件测试 | MIT | ✅ |
| `happy-dom` | 最新 | 测试 DOM | MIT | ✅ |
| `eslint` | ^9 | 代码检查 | MIT | ✅ |
| `eslint-plugin-vue` | ^9 | Vue 规则 | MIT | ✅ |
| `typescript-eslint` | ^8 | TS 规则 | MIT | ✅ |
| `prettier` | ^3 | 格式化 | MIT | ✅ |
| `@types/node` | 最新 | Node 类型 | MIT | ✅ |

## 4. 后端依赖

| crate | 版本 | 用途 | 许可证 | 商用 | 选型结论 |
|---|---|---|---|---|---|
| `tauri` | 2 | 桌面容器 | MIT OR Apache-2.0 | ✅ | 保留 |
| `tauri-build` | 2 | 构建脚本 | MIT OR Apache-2.0 | ✅ | 保留 |
| `serde` | 1 | 序列化 | MIT OR Apache-2.0 | ✅ | 保留 |
| `serde_json` | 1 | JSON | MIT OR Apache-2.0 | ✅ | 保留 |
| `sqlx` | 0.8 | 数据库访问 | MIT OR Apache-2.0 | ✅ | 保留，精确锁版本（见 5.3） |
| `tokio` | 1 | 异步运行时 | MIT | ✅ | 保留 |
| `uuid` | 1 | 主键 | MIT OR Apache-2.0 | ✅ | 保留 |
| `chrono` | 0.4 | 时间 | MIT OR Apache-2.0 | ✅ | 保留 |
| `sha2` | 0.10 | 文件哈希 | MIT OR Apache-2.0 | ✅ | 保留 |
| `hex` | 0.4 | 哈希编码 | MIT OR Apache-2.0 | ✅ | 保留 |
| `thiserror` | 2 | 领域错误 | MIT OR Apache-2.0 | ✅ | 保留 |
| `anyhow` | 1 | 边界错误聚合 | MIT OR Apache-2.0 | ✅ | 保留，不进 domain |
| `tracing` | 0.1 | 结构化日志 | MIT | ✅ | 保留 |
| `tracing-subscriber` | 0.3 | 日志输出 | MIT | ✅ | 保留 |
| `zip` | 4.6 | EPUB 解包 | MIT | ✅ | 保留，仅启用 `deflate`；S1-1 / M2.1 验证 |
| `quick-xml` | 0.39 | OPF / NCX / NAV 解析 | MIT | ✅ | 保留，M2.1 导入使用 |
| `encoding_rs` | 0.8 | TXT 编码转换 | Apache-2.0 OR MIT | ✅ | 保留，M2.3 文本导入使用 |
| `chardetng` | 0.1 | 编码检测 | Apache-2.0 OR MIT | ✅ | 保留 |
| `walkdir` | 2 | 目录遍历 | MIT OR Apache-2.0 | ✅ | 保留 |
| `tempfile` | 3 | 临时文件与测试 | MIT OR Apache-2.0 | ✅ | 保留 |
| `regex` | 1 | 文本处理 | MIT OR Apache-2.0 | ✅ | 保留 |
| `mime_guess` | 2 | MIME 推断 | MIT | ✅ | 可选 |

### Tauri 插件

| 插件 | 用途 | 许可证 | 商用 | V1 |
|---|---|---|---|---|
| `tauri-plugin-dialog` | 文件对话框 | MIT OR Apache-2.0 | ✅ | 已接入，capability 仅开放 `dialog:allow-open` |
| `tauri-plugin-global-shortcut` | 全局快捷键 | MIT OR Apache-2.0 | ✅ | 已接入，capability 仅开放 register / unregister / is-registered |
| `tauri-plugin-fs` | 受控文件读取 | MIT OR Apache-2.0 | ✅ | 必需 |
| `tauri-plugin-opener` | 打开外部链接 | MIT OR Apache-2.0 | ✅ | 必需 |
| `tauri-plugin-log` | 统一日志 | MIT OR Apache-2.0 | ✅ | 必需 |
| `tauri-plugin-single-instance` | 单实例 | MIT OR Apache-2.0 | ✅ | 推荐 |
| `tauri-plugin-window-state` | 记住窗口状态 | MIT OR Apache-2.0 | ✅ | 推荐 |
| `tauri-plugin-store` | 轻量设置存储 | MIT OR Apache-2.0 | ✅ | 可选 |
| `tauri-plugin-updater` | 自动更新 | MIT OR Apache-2.0 | ✅ | V1 不做 |

## 5. 选型评估

本节只记录「有明确替代方案」的四个库。其余库没有值得比较的替换对象，或替换收益明显小于成本。

判断标准：不追求「最强」，只追求「在当前约束下最合适」。迁移成本包括学习、集成、调试和未来升级。

### 5.1 epub.js

| 方案 | 许可证 | 更强在哪 | 弱在哪 | 结论 |
|---|---|---|---|---|
| **epub.js** | BSD-2-Clause | 示例多、API 简单、社区相对大 | 维护慢、0.3.x 长期、复杂 EPUB 要打补丁 | 已选（S1-1 零失败，见 ADR 0006） |
| **foliate-js** | MIT | 更现代、更轻、Web Components、多格式（EPUB / MOBI / FB2 / CBZ） | 不是标准 npm 包、文档少、无 TypeScript 类型 | 回退方案（触发条件见 ADR 0006） |
| **Readium Web Toolkit** | BSD-3-Clause | EPUB 3 规范最完整、Readium CSS、LCP | 包大、API 复杂、学习成本高 | 严肃场景备选 |

**谁真的更强**

- 规范与 EPUB 3 完整性：Readium 最强。
- 现代与轻量：foliate-js 更强。
- 上手速度与资料：epub.js 最强。

**判断**：S1-1 用 9 本真实样本验证了 epub.js 与 foliate-js：渲染、目录、CFI、翻页、选区均通过，无失败类别。按既定决策线 V1 采用 epub.js，`ReaderAdapter` 隔离；foliate-js（上游 MIT）保留为回退。Tauri 协议、50 MB 大文件、加密字体、脚注跳转作为 M2 集成门禁，结果见 [S1-1 验证记录](validation/s1-1-epub-engines/README.md) 与 [ADR 0006](ADR/0006-epub-engine.md)。

### 5.2 Tailwind 4

| 方案 | 许可证 | 更强在哪 | 弱在哪 | 结论 |
|---|---|---|---|---|
| **Tailwind 4** | MIT | 文档最多、AI 生成最准、生态最大 | v4 新、插件迁移 | 保留 |
| **UnoCSS** | MIT | 引擎更快、规则可完全自定义、按需生成、支持 attributify | 文档少、熟悉度低 | 备选 |
| **Panda CSS** | MIT | 类型安全、零运行时、适合组件库 | 学习曲线、生态小 | 备选 |
| **Vanilla Extract** | MIT | 类型安全 CSS、零运行时 | 构建配置复杂 | 备选 |

**谁真的更强**

- 性能与可定制：UnoCSS 更强。
- 类型安全：Panda CSS、Vanilla Extract 更强。
- 生态与资料：Tailwind 最强。

**判断**：单人项目，「能查到答案」比「快 20%」更值钱。只有当你需要完全自定义原子类体系，或对构建速度极度敏感时，UnoCSS 才是真正的升级。

### 5.3 SQLx

| 方案 | 许可证 | 更强在哪 | 弱在哪 | 结论 |
|---|---|---|---|---|
| **SQLx 0.8** | MIT OR Apache-2.0 | 异步、贴近 SQL、编译期校验 | 0.x、API 会动 | 保留，精确锁版本 |
| **Diesel** | MIT OR Apache-2.0 | 最成熟、类型安全最强、查询 DSL | 同步为主、异步要 `diesel-async` | 备选 |
| **SeaORM** | MIT OR Apache-2.0 | 异步 ORM、实体关系、迁移工具 | 抽象重、复杂查询仍要 raw SQL | 备选 |
| **rusqlite** | MIT | 最轻、直接绑定 SQLite | 同步、手写 SQL 多、无编译期校验 | 备选 |

**谁真的更强**

- 成熟度与类型安全：Diesel 最强。
- 异步与 Tauri 适配：SQLx 最顺。
- ORM 便利：SeaORM 更强，但本项目不需要重 ORM。

**判断**：Tauri 是 tokio 异步环境，SQLx 是自然选择。Diesel 更强但要把异步包起来，反而增加复杂度。

### 5.4 Zod

| 方案 | 许可证 | 更强在哪 | 弱在哪 | 结论 |
|---|---|---|---|---|
| **Zod 4** | MIT | 生态最大、文档多、表单库集成好 | 包体大、v4 有 breaking change | 保留 |
| **Valibot** | MIT | 包体极小（约 1–2 KB）、模块化、tree-shakable | 生态小、示例少 | 备选 |
| **ArkType** | MIT | 性能最快、类型推断最强、语法接近 TS | 较新、生态小 | 备选 |
| **TypeBox** | MIT | JSON Schema 优先、适合 OpenAPI | API 风格不同 | 备选 |
| **Effect Schema** | MIT | 功能最强（transform、brand、异步） | 学习曲线陡、抽象重 | 备选 |

**谁真的更强**

- 运行时性能：ArkType 最强。
- 包体：Valibot 最强。
- 生态与上手：Zod 最强。

**判断**：桌面应用不在乎十几 KB。Zod 的文档和示例能省大量时间。只有 IPC 校验成为性能瓶颈（几乎不可能）时才评估 ArkType。

### 5.5 按优先级选型

| 优先级 | 选择 |
|---|---|
| 少踩坑、快出活 | 当前组合：epub.js + Tailwind + SQLx + Zod |
| EPUB 规范完整 | Readium |
| EPUB 现代轻量 | foliate-js |
| 样式性能与可定制 | UnoCSS |
| 数据库类型安全到极致 | Diesel |
| 校验性能到极致 | ArkType |
| 校验包体到极致 | Valibot |

### 5.6 迁移判断

以上四个库都在合格线以上，且都开源免费可商用。不建议现在更换，理由：

1. 「更强」的替代都各有明显短板，换过去是把已知问题换成未知问题。
2. 真正的风险不在选型，在缺少适配层。只要 `ReaderAdapter`、`EditorAdapter` 等接口在，换库只是换实现。
3. S1-1 已完成 epub.js 与 foliate-js 的真实样本对比，结论见 [S1-1 验证记录](validation/s1-1-epub-engines/README.md) 与 [ADR 0006](ADR/0006-epub-engine.md)；剩余集成门禁在 M2 复验。

## 6. 缺口

| 缺口 | 候选 | 状态 |
|---|---|---|
| 中文分词 | `jieba-rs`（MIT）、`lindera`（MIT）、2-gram 自研 | 未定，M1 spike |
| E2E 测试 | `tauri-driver` + WebdriverIO | 未定，M0 计划 |
| 后端 EPUB 解析 | `epub` crate 或 `zip` + `quick-xml` | 已选 `zip 4.6` + `quick-xml 0.39`（均 MIT），M2.1 导入使用；只读容器/OPF/NAV/NCX，并限制条目数与解压体积 |

## 7. 版本与升级策略

- 前端：`package.json` 用 `^` 锁主版本，提交 `pnpm-lock.yaml`。
- Rust：常规 crate 用 `^` 主版本；SQLx 等 0.x 用 `=` 精确锁。
- 每季度集中升级一次，跑全量测试，不追最新。
- 升级前读 changelog，记录 breaking change。
- 不为「顺手」升级大版本；大版本升级单独开任务。
- pnpm 12 要求显式允许依赖的构建脚本；`pnpm-workspace.yaml` 的 `allowBuilds` 只列已确认安全项。当前为 `esbuild`、`core-js`、`es5-ext`（后两者是 epubjs 传递依赖，安装脚本仅打印提示信息，不写文件、不联网）。新增条目需说明理由。
- 安装 TipTap 3.35.2 时 pnpm 将相关包写入 `minimumReleaseAgeExclude`，属于版本年龄策略的例外；升级 TipTap 时重新评估并清理不再需要的条目。
- Rust MSRV 为 **1.94**：由 `tauri 2.13`（1.92）与 `tauri-plugin-dialog 2.9`（1.94）决定。低于该版本不保证可编译。

## 8. 新增依赖检查清单

1. 能说出它支撑哪个具体功能。
2. 最近半年有 release。
3. 许可证允许闭源商用，不是 GPL / AGPL。
4. 不是付费扩展（TipTap Pro、Tailwind Plus 等）。
5. 有维护者响应 issue。
6. 包体积可接受。
7. 高风险库是否已有适配层。
8. 更新本文件与 `THIRD_PARTY_NOTICES.md`。

## 9. 发布合规

- 用 `license-checker`（前端）与 `cargo-about`（Rust）生成许可证清单。
- 产出 `THIRD_PARTY_NOTICES.txt`，随安装包或 About 页提供。
- 扫描传递依赖，发现 GPL / AGPL 立即处理。
- 字体只用 SIL OFL 或系统字体，不打包微软雅黑等商业字体。
- 不使用 TipTap Pro 扩展。
