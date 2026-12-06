# 阅读器背景图验证

## 范围

第三批阅读体验增强：阅读器背景图（全局）。

- 通过文件对话框选择 PNG / JPG / WebP，单张上限 10 MB。
- 图片复制到资料库 `library/backgrounds/`，不引用外部路径。
- 支持开关、透明度、填充方式（铺满 / 完整 / 平铺）、模糊。
- 移除背景图时删除托管文件，并在删除失败时写入 `pending_cleanup`。
- 设置保存在 `app_settings` 的 `reader.background` 键，随 SQLite 备份恢复；图片位于 `library/`，随资料库备份。

## 实现要点

- 后端校验真实文件头，不信任扩展名：PNG / JPEG / WebP 魔数，其余拒绝。
- 复用 `FileStorageService::import_into_library`：先写临时文件，再原子重命名。
- 旧图片在更换或清除时通过 `remove_or_queue` 删除。
- `app_settings` 只存 `enabled`、`relativePath`、`opacity`、`fill`、`blur`。
- 前端图片 URL 走既有 `asset.localhost` 协议，只允许读取 `library/` 内文件。
- EPUB：背景图模式下 iframe 的 `html, body` 背景设为透明，图片绘制在阅读页根节点，正文仍在上层。
- TXT / Markdown / PDF：阅读页根节点绘制图片层，正文容器保持透明或跟随配色。

## 验证环境

- Windows，`pnpm tauri dev`，WebView2。
- TXT：`龙族`，第 2 章。
- EPUB：临时最小书籍，验证后删除。
- 测试图片：640×400 渐变 PNG，13 KB。
- 测试参数：透明度 0.55（TXT）/ 0.45（EPUB），铺满，模糊 4 px。

## 结果

- TXT：
  - 背景层 `background-image: url("http://asset.localhost/backgrounds/<uuid>.png")`；
  - `background-size: cover`，`background-repeat: no-repeat`；
  - `opacity: 0.55`，`filter: blur(4px)`；
  - 截图 `background-reader.png`。
- EPUB：
  - iframe `body` 与 `html` 背景均为 `rgba(0, 0, 0, 0)`；
  - 正文段落正常渲染，图片透过 iframe 显示；
  - 截图 `background-epub.png`。
- 设置面板：
  - 显示文件名、移除、启用开关、透明度、填充方式、模糊；
  - 截图 `background-settings.png`。
- 持久化：`reader_background_get` 返回与保存一致的设置。
- 清理：`reader_background_clear` 后 `library/backgrounds/` 为空，`app_settings` 中的 `reader.background` 记录删除。

## 边界

- 本批为**全局背景图**；按书覆盖与亮色 / 暗色两套图见 [按书背景图与亮暗两套图](../reader-background-per-book/README.md)。
- 不做自定义界面 CSS，只改阅读页背景层。
