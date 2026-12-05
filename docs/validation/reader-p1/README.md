# P1 阅读设置与阅读配色

- 版本：`0.0.0`（开发构建）
- 日期：2026-12-05
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放
- 驱动方式：`pnpm tauri dev` + 临时 CDP 脚本

## 目标

1. 阅读页可调字号、行距、页宽、段间距、字体与对齐。
2. 阅读配色与应用皮肤分开，可跟随外观或固定亮暗。
3. EPUB iframe、TXT / Markdown 正文、PDF 外围三层表面保持一致。
4. 高亮色跟随阅读配色。
5. 阅读页补状态栏与全屏。

## 实现

- 新增 `src/theme/readerPalettes.ts`：宣纸、青禾、墨色、雪白，每套含亮 / 暗两侧。
- 新增 `src/features/reader/services/readerPreferences.ts`：偏好默认值、范围校验与 `localStorage` 持久化。
- 新增 `src/features/reader/services/readerStyles.ts`：EPUB iframe 样式生成与系统字体栈。
- 新增 `src/features/reader/components/ReaderSettingsPanel.vue`：阅读设置面板。
- `ReaderPage.vue` 在根节点局部覆盖语义 token，阅读页配色不污染其他页面。
- `EpubReaderAdapter.setReaderStyle()` 使用 epub.js `themes.registerCss()` + `select()` / `update()`，新 section 渲染后再次应用。
- TXT / Markdown 按空行拆段，应用字号、行距、页宽、对齐与段间距。
- PDF 外围背景跟随阅读配色，canvas 页面保持白底。
- 高亮色从当前配色取色，切换配色后重新渲染。
- 全屏使用 Tauri `setFullscreen` / `isFullscreen`，capability 增加对应权限；离开阅读页退出全屏。

## 验证结果

| 检查项                       | 结果                                 | 证据                               |
| ---------------------------- | ------------------------------------ | ---------------------------------- |
| EPUB iframe 背景             | `rgb(24, 29, 24)`                    | `epub-eye-dark.png`                |
| EPUB 正文颜色                | `rgb(220, 229, 215)`                 | `result.json`                      |
| EPUB 字号 / 行距             | `17px` / `32.3px`                    | `result.json`                      |
| EPUB 页宽                    | `720px`                              | `result.json`                      |
| TXT 段落数 / 段间距          | `10` / `13.6px`                      | `text-eye-dark.png`、`result.json` |
| PDF 外围背景                 | `rgb(24, 29, 24)`                    | `pdf-eye-dark.png`                 |
| PDF 页面白底                 | `rgb(255, 255, 255)`                 | `result.json`                      |
| 应用深色 + 阅读跟随          | 阅读页 `rgb(27, 25, 22)`             | `result.json`                      |
| 应用深色 + 阅读固定浅色      | 阅读页 `rgb(247, 243, 232)`          | `app-dark-reader-light.png`        |
| 字号滑杆                     | 改为 `22px` 后 iframe 与持久化值同步 | `result.json`                      |
| 全屏                         | `isFullscreen = true`，无权限错误    | `result.json`                      |
| 控制台错误                   | 0                                    | `result.json`                      |
| 前端测试                     | 29 passed                            | `pnpm test`                        |
| `pnpm build` / `check:theme` | 通过                                 | 命令输出                           |

## 截图

- `reader-settings.png`：阅读设置面板。
- `epub-paper-light.png`：宣纸 + 浅色 EPUB。
- `epub-eye-dark.png`：青禾 + 深色 EPUB，面板同步。
- `text-eye-dark.png`：青禾 + 深色 TXT，段落间距生效。
- `pdf-eye-dark.png`：青禾 + 深色 PDF，外围跟随、页面保持白底。
- `app-dark-reader-light.png`：应用深色、阅读固定浅色，证明两层配色独立。

## 已知边界

- 阅读偏好暂存 `localStorage` 的 `ripple.reader.preferences`，尚未迁移到 SQLite `app_settings`。
- PDF 页面内容不强制反色；只让外围跟随阅读配色。
- 专注模式（隐藏应用外壳）未单独实现；当前提供原生窗口全屏。
- PDF 文本层、缩放、页码跳转与大纲仍未实现。
- EPUB 的 `max-width` 已注入正文，但固定版式 / 双页书籍仍需单独验证。
- 全屏只在 Windows 开发构建验证；高对比度模式、多显示器与生产安装包未验证。
- 测试使用 Readest 公开夹具 `sample-alice.epub`、`sample-paper.pdf` 和 `readest-e2e-sample.txt`，仅用于验证，未把夹具或参考项目代码加入 Ripple 仓库。

## 验证后清理

- 临时 CDP 脚本与截图在 `build/reader-p1/`，验证后删除。
- 本机导入的测试书籍与资料库文件在验证后清理。
- `tauri.conf.json` 的临时 `--remote-debugging-port=9222` 在验证后移除。
