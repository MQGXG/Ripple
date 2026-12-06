# 按书背景图与亮暗两套图验证

## 范围

在全局背景图基础上扩展：

- **全局默认 + 按书覆盖**：没有本书覆盖时跟随全局；可以单独为本书设置，或恢复跟随全局。
- **亮色 / 暗色各一张图**：两套图独立选择，透明度、填充方式、模糊也各自保存。
- 图片仍托管在 `library/backgrounds/`，设置存 `app_settings`：
  - 全局：`reader.background`
  - 按书：`reader.background.book.<bookId>`

## 语义

- `reader_background_get({ bookId })` 返回 `{ global, book }`。
- `book` 为 `null` 表示本书跟随全局；`book` 非空表示本书完整覆盖。
- 「自定义本书」会创建本书设置，沿用全局的显示参数但**不复制图片文件**，避免两个作用域共享同一文件导致删除冲突。
- 「恢复跟随全局」删除本书设置与其图片文件。
- 全局重置删除全局设置与全局两套图片；本书覆盖不受影响。

## 验证环境

- Windows，`pnpm tauri dev`，WebView2。
- 测试书籍：`龙族`（TXT），第 2 章。
- 测试图片：亮色渐变与深色渐变各一张。
- 全局：亮色图 + 暗色图，透明度 55% / 65%，模糊 2 / 6 px。
- 本书：故意交换亮暗图片，便于确认本书覆盖生效。

## 结果

- 全局亮色：背景层使用全局亮色图，`opacity 0.55`、`blur(2px)`。
- 全局暗色：背景层切换为全局暗色图，`opacity 0.65`、`blur(6px)`。
- 本书亮色：背景层使用本书亮色图，与全局亮色图不同。
- 本书暗色：背景层使用本书暗色图，与全局暗色图不同。
- 本书覆盖期间，全局两套图片路径保持不变。
- 恢复跟随全局后，`book` 为 `null`，背景层回到全局亮色图。
- 清理后 `library/backgrounds/` 为空，`app_settings` 无 `reader.background*` 记录。
- 截图：
  - `global-light.png` / `global-dark.png`
  - `book-light.png` / `book-dark.png`
  - `panel-book-light.png` / `panel-book-dark.png` / `panel-global.png`
  - `book-reset.png`

## 边界

- 本书覆盖是完整覆盖，不按亮色 / 暗色分别继承全局。
- 删除书籍时会同步删除本书的背景设置与两套图片；文件删除失败写入 `pending_cleanup`。该行为由 `BookDeletionService` 单元测试覆盖。
