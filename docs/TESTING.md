# 测试策略

> 状态：V1.0 基线
> 读者：全体开发
> 上游：[ARCHITECTURE.md](ARCHITECTURE.md)
> 下游：[ACCEPTANCE.md](ACCEPTANCE.md)

## 1. 前端

> 现状：前端已有 46 个测试文件、269 个用例，覆盖 IPC schema、阅读器 composable / service、写作 Markdown 转换、EditorAdapter 与自动保存；组件测试、Store 测试与 E2E 仍未系统落地，以下为目标要求。准确基线见 [CURRENT_STATE.md](CURRENT_STATE.md)。

- **组件测试**：列表、搜索框、编辑器工具栏、阅读控制。
- **Store 测试**：加载、筛选、保存状态。
- **Service 测试**：IPC 参数和响应转换。
- **自动保存测试**：防抖、请求乱序、失败重试。

工具：Vitest + Vue Test Utils。组件测试避免依赖真实 Tauri IPC，统一 mock `services/ipc`。

### 1.1 M4 写作测试（已接入）

前端：

- Zod schema 与 IPC fixtures：文件夹、文档、版本、资源。
- feature service 入参与返回结构。
- `EditorAdapter`：挂载、设置内容、读取 JSON / 纯文本、格式命令、图片相对路径。
- Markdown 转换：支持子集往返、表格 / 任务列表 / 远程图片警告、链接协议拒绝。
- `useWriterAutoSave`：1000ms 防抖、5000ms 最大等待、串行队列、revision 冲突、失败保留 dirty、flush。
- Writer 页面组件：文件夹树、文档列表、保存状态、版本抽屉。

后端：

- 文件夹 CRUD、树形删除、文档移动到未分组。
- 文档 CRUD、列表过滤、软删除 / 恢复 / 彻底删除。
- revision 条件更新、冲突错误、事务回滚。
- 版本号递增、自动 / 手动保留策略、恢复生成新版本。
- 图片资源引用计数、`pending_cleanup`、路径越界拒绝。
- TipTap JSON 文本提取与字数统计。

## 2. Rust 后端

- Domain 单元测试。
- Repository 集成测试（使用临时 SQLite 文件）。
- 文件存储测试（临时目录，验证复制、重命名、清理）。
- 导入流程测试。
- 数据库 migration 测试（新装 + 升级）。
- 备份与恢复测试。

工具：`cargo test`。集成测试使用独立临时目录，不触碰用户数据。

## 3. 端到端验收

至少覆盖：

1. 首次启动并创建资料库。
2. 导入 EPUB、PDF、TXT、Markdown。
3. 关闭并重新打开应用，书籍仍存在。
4. 阅读并保存进度。
5. 创建书签、高亮和批注。
6. 从阅读内容创建摘录。
7. 创建、编辑和保存文档。
8. 重新打开文档，内容正确恢复；版本快照与恢复可用；Markdown 导入 / 导出可用。
9. 全局搜索能找到书籍、文档、摘录。
10. 创建备份并成功恢复。
11. Windows 安装包可安装、启动和卸载。

## 4. 按需测试

只运行本次改动涉及的测试：

```powershell
cargo test <module>
pnpm vitest run <file>
```

不要求每次改动都跑全量，但发版前跑全量。

## 5. 测试数据

- 使用 `tests/fixtures/` 下的小型样本（EPUB / PDF / TXT / MD）。
- 不把大文件入库。
- 中文搜索测试需要独立中文语料。

## 6. 验证证据

- 每次任务建 `docs/validation/<任务名>/`。
- 只放精选 README、关键截图（单图 ≤ 300 KB）、日志片段与小型结果文件。
- 单目录 ≤ 5 MB。
- 原始截图包、录屏、全尺寸原图不入库。

详见 [validation/README.md](validation/README.md)。

## 7. 门禁

提交前：

- `cargo fmt --check`
- `cargo clippy --all-targets -- -D warnings`
- `pnpm lint`
- `pnpm typecheck`
- `pnpm test`
- `pnpm build`（捕获 SFC 模板编译错误，`vue-tsc` 不覆盖这类问题）
- `pnpm check:theme`（禁止裸 hex、默认调色板与旧品牌别名）
- `pnpm check:structure`（超长文件、同名冲突、直接 invoke 与空目录）
- `pnpm check:layers`（domain / application / command 依赖方向与前端平台适配提示）
- 相关测试通过

发版前额外：

- 全量测试
- 安装包安装 / 升级 / 卸载验证
- 备份恢复验证
