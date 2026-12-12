# 备份与恢复

> 状态：M5 备份恢复已实现；全局搜索已在 M5 实现，见 [SEARCH.md](SEARCH.md)
> 读者：后端 / 前端开发
> 上游：[STORAGE.md](STORAGE.md)、[DATABASE.md](DATABASE.md)
> 下游：[SECURITY.md](SECURITY.md)

## 1. 当前能力

- 完整备份为单个 `.zip`。
- 备份包含：
  - SQLite 一致性快照 `database/app.sqlite`
  - 当前资料库根目录下的书籍、附件、封面、背景与导入音效等文件（`library/fonts/` 除外）
  - `manifest.json` 清单
- 资料库迁移到自定义位置后，备份与恢复都使用 `library-root.json` 指向的当前目录；旧默认 `library/` 不参与。
- 系统数据迁移到自定义位置后，备份暂存使用 `system-root.json` 指向的 `cache/`，章节快照、自动备份与恢复安全副本使用其 `backups/`。
- 字体不进入备份；恢复时保留本机已有字体。
- 清单记录：
  - 备份格式版本
  - 应用版本
  - 数据库 schema 版本
  - 创建时间
  - 每个文件的相对路径、大小、SHA-256
- 备份先写入缓存临时目录，成功后再移动到目标路径。
- 恢复前完整校验清单、文件大小与 SHA-256。
- 恢复采用“暂存 + 重启后应用”：
  - 准备阶段解压到 `cache/restore-<uuid>/`
  - 写入 `pending-restore.json`
  - 应用重启时、打开数据库池之前应用恢复
- 恢复前自动把当前 `database/` 与 `library/` 移到
  `backups/restore-safety-<timestamp>/`。
- 恢复失败自动回滚到安全副本。

## 2. 备份格式

```text
manifest.json
database/app.sqlite
library/...
```

`manifest.json`：

```json
{
  "format": "ripple-backup",
  "formatVersion": 1,
  "appVersion": "0.1.0",
  "schemaVersion": "1",
  "createdAt": "2026-12-08T00:00:00Z",
  "files": [
    {
      "path": "database/app.sqlite",
      "size": 1048576,
      "sha256": "..."
    }
  ]
}
```

约束：

- 只接受 `format = ripple-backup`。
- `formatVersion` 大于当前支持版本时拒绝。
- 备份路径必须是绝对路径，扩展名必须是 `.zip`。
- 备份文件不能写入 `library/`、`database/` 或 `cache/`。
- 清单中的路径必须是相对路径，不允许 `..`、盘符或绝对路径。
- 解压时逐个文件校验大小与 SHA-256，不信任 ZIP 内部路径。

## 3. 数据库快照

使用 SQLite `VACUUM INTO` 生成一致性快照：

- 不直接复制 WAL 状态下的主数据库文件。
- 快照是独立 SQLite 文件，不依赖 `-wal` / `-shm`。
- 快照完成后再复制 `library/` 文件。

## 4. 自动备份

设置页可配置：

- 自动备份开关。
- 备份目录。
- 备份频率：5 / 10 / 30 / 60 分钟或每天。
- 保留份数：1–100，默认 10。
- 最近备份时间。

自动备份由应用内调度器执行：

- 应用打开期间每 60 秒检查一次是否到期。
- 启动后延迟 60 秒再执行第一次检查，避免与数据库初始化、书库加载抢 I/O。
- 关闭应用后不运行后台服务；错过的备份在下次打开后补跑。
- 文件名：`ripple-auto-<时间戳>-<随机短 ID>.zip`。
- 成功后按文件名排序，只保留最近 N 个 `ripple-auto-*.zip`，手动备份不会被清理。
- 设置保存在 `app_settings` 的 `ui.backup`。
- 手动「立即备份」也会更新最近备份时间。

注意：当前自动备份是**完整备份**，会复制 SQLite 快照与整个 `library/`；频率过高会占用磁盘和 I/O。需要更频繁的轻量保护时，应使用章节级快照。

### 4.1 章节级快照

设置页可单独配置：

- 章节快照开关。
- 快照频率：1 / 5 / 10 / 30 / 60 分钟或每天。
- 每章保留份数：1–100，默认 20。

行为：

- 章节自动保存成功后触发；前端按频率节流，避免每次 1 秒自动保存都写文件。
- 关闭窗口、离开写作页、删除章节前强制快照一次。
- 目录：

```text
backups/chapters/<workId>/<documentId>/
  <YYYYMMDD-HHMMSS-mmm>-r<revision>.txt
  <YYYYMMDD-HHMMSS-mmm>-r<revision>.json
```

- `.txt` 是纯正文，便于直接打开找回。
- `.json` 包含作品 ID、章节 ID、标题、revision、TipTap `contentJson`、`contentText`、更新时间与快照时间。
- 每章只保留最近 N 份，删除时同时删除对应 `.txt` 和 `.json`。
- 当前没有单章快照恢复 UI；可从快照目录手动取回正文，单章恢复界面后续补。
- 章节快照不替代完整备份：它只保证单章正文可找回，不包含书籍、设置、字体等。

## 5. 备份流程

```text
用户选择目标 .zip
   │
   ▼
校验目标路径
   │
   ▼
VACUUM INTO 生成数据库快照
   │
   ▼
复制 library/ 到缓存暂存目录
   │
   ▼
计算每个文件 SHA-256 + 大小
   │
   ▼
写入 manifest.json
   │
   ▼
压缩到临时 zip
   │
   ▼
移动到用户选择的目标路径
   │
   ▼
清理缓存暂存目录
```

失败时：

- 删除缓存暂存目录；
- 不覆盖已有目标文件；
- 返回 `BACKUP_FAILED`，不写用户文档内容到日志。

## 6. 恢复流程

### 准备

1. 用户选择备份 `.zip`。
2. 读取并校验 `manifest.json`。
3. 解压到 `cache/restore-<uuid>/`。
4. 逐文件校验大小与 SHA-256。
5. 写入根目录 `pending-restore.json`。
6. 前端提示并调用应用重启。

### 启动时应用

1. 应用启动，创建资料库目录。
2. 打开数据库池之前读取 `pending-restore.json`。
3. 校验暂存目录必须位于 `cache/` 下。
4. 再次校验暂存文件。
5. 创建 `backups/restore-safety-<timestamp>/`。
6. 把当前 `database/`、`library/` 移动到安全副本。
7. 把暂存数据库复制到 `database/app.sqlite`，暂存 `library/` 复制回 `library/`。
8. 删除 `pending-restore.json` 与暂存目录。
9. 再打开数据库池并执行 migration。

失败时：

- 删除新写入的 `database/` 与 `library/`；
- 把安全副本移回原位；
- 删除 `pending-restore.json`，避免每次都阻塞启动；
- 保留安全副本供人工检查。

## 7. IPC 命令

```text
backup_create           { input: { path } } -> BackupSummary
backup_create_auto      { input: { directory, retention } } -> BackupSummary
backup_inspect          { input: { path } } -> BackupInspection
backup_prepare_restore  { input: { path } } -> RestorePreparation
app_restart             -> void
```

详见 [IPC_API.md](IPC_API.md)。

## 8. 当前限制

- 备份不加密。
- 备份是全量，不做增量。
- 自动备份只在应用打开时运行；关闭期间不会后台执行，下次打开补跑。
- 自动备份是完整备份，会复制整个 `library/`；频率过高会占用磁盘与 I/O。
- 恢复必须重启应用。
- 恢复前没有逐章预览。
- 不校验目标应用版本是否低于备份应用版本；用旧版本打开新备份可能失败。
- 章节级 `.txt + .json` 快照已实现，但还没有单章快照恢复 UI。
- 备份文件体积受资料库文件总量影响。

## 9. 测试

- `cargo test --lib backup`：
  - 创建、检查、准备恢复
  - 应用待恢复包
  - 安全副本
  - 非法目标路径
  - 自动备份命名与保留轮转
- 前端：`settings-backup`、`backup-preferences` service 测试。
- 手工验证：
  - 创建备份后检查 ZIP 内 `manifest.json`、`database/app.sqlite`、`library/`。
  - 修改正文与图片后恢复，确认数据库与文件都回到备份时状态。
  - 恢复失败时确认安全副本存在且当前资料库可继续使用。
  - 浅色 / 深色 / 皮肤与 125%–175% 缩放下的设置页。
