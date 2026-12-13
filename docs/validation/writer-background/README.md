# 码字台背景图验证

> 状态：**待真机冒烟**（自动化门禁已通过，命令与 DTO 契约已由测试覆盖）。

## 范围

阶段 2b：码字台 / 编辑器可独立选背景图，与设置 · 外观背景图、阅读器背景图互不影响。

- 通过文件对话框选择 PNG / JPG / WebP，单张上限 10 MB，后端校验真实文件头。
- 图片复制到资料库 `library/backgrounds/writer-<uuid>.<ext>`，不引用外部路径。
- 亮色 / 暗色两侧各一张图，侧别由 `useWriterAppearance` 按独立页配色明暗或应用外观主题推导。
- 支持启用开关、透明度（5%–100%）、填充（铺满 / 完整 / 平铺）、模糊（0–24 px）、移除与恢复默认。
- 设置保存在 `app_settings` 的 `ui.writer.background` 键（由 `writer_background_*` 专用命令维护，不在 `settings_set` 白名单内），随 SQLite 备份恢复；图片随资料库备份。
- 背景层由 `src/theme/backgroundLayer.ts` 的 `backgroundSlotStyle()` 生成，与阅读器共用规则，绘制在写作页根节点、正文之下。

## 实现要点

- 命令：`writer_background_get` / `save` / `set_image` / `clear_image` / `reset`，返回统一的 `WriterBackground`。
- `save` 归一化 `opacity` / `blur` / `fill`；`get` 裁剪丢失的图片路径并把 `enabled` 收敛为「确实有图」。
- 更换与清除旧图通过 `FileStorageService::remove_or_queue`，删除失败写入 `pending_cleanup`。
- 前端 URL 走 `asset.localhost` 协议；`writer_background.json` fixture 由 Rust `dto/contract.rs` 与前端 `ipc-fixtures.test.ts` 双向校验。
- `tests/frontend/ipc.test.ts` 比对 `lib.rs` 注册命令与 `Commands` 常量集合。

## 待验证清单（真机）

- Windows，`pnpm tauri dev`，WebView2，浅色 / 深色 / 预设皮肤 + 100–175% 缩放。
- 写作设置「更多 → 背景图」：亮 / 暗侧切换、选图、更换、移除、恢复默认，错误提示（非图片 / 超 10 MB）。
- 透明度、填充、模糊拖动与提交后是否即时生效；重启应用后设置是否持久化。
- 背景层是否确实在正文之下、工具栏 / 目录 / 设置抽屉 / 对话框在上层且可读。
- 与设置 · 外观背景图同时启用时的叠加观感；独立稿纸配色 + 自定义纸色浓度时的正文对比度。
- 切换应用主题浅 / 深时是否按侧别换图；跟随外观模式与独立配色模式下侧别推导是否一致。
