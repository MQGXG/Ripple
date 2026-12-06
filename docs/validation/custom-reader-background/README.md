# 阅读器自定义背景色验证

## 范围

- 新增「自定义背景色」阅读设置：在预设配色之外选取任意背景色。
- 只覆盖阅读页根节点的 `--ripple-canvas` 等语义 token，不修改应用外壳与其他页面。
- 正文、强调色、边框、选区色由背景色按对比度自动推导。
- 选择任一预设配色会自动关闭自定义背景，回到预设配色。

## 验证环境

- Windows，`pnpm tauri dev`，WebView2。
- 测试书籍：`龙族`（TXT），第 4 章。
- 偏好写入 `localStorage` 的 `ripple.reader.preferences`。

## 结果

### 深色自定义背景 `#1e2630`

- 阅读页 `--ripple-canvas`：`#1e2630`。
- 正文 `--ripple-text`：`#f5efe4`。
- EPUB iframe（文本渲染器）背景：`rgb(30, 38, 48)`，正文：`rgb(245, 239, 228)`。
- 正文对比度：13.34。
- 截图：`dark-settings.png`（设置面板滚动到「自定义背景色」，显示色值 `#1e2630`、开关「已开启」）。

### 浅色自定义背景 `#f3e8d2`

- 阅读页 `--ripple-canvas`：`#f3e8d2`。
- 正文 `--ripple-text`：`#29241d`。
- iframe 背景：`rgb(243, 232, 210)`，正文：`rgb(41, 36, 29)`。
- 正文对比度：12.67。
- 截图：`light-reader.png`。

### 持久化

- 刷新页面并重新进入阅读页后，`customBackgroundEnabled` 与 `customBackgroundColor` 从 `localStorage` 恢复，背景保持一致。

### 归一化

- 非法色值（如 `invalid`）回退到默认色。
- 选择预设配色时 `customBackgroundEnabled` 自动置为 `false`。

## 说明

- 本次只做自定义背景色，不做背景图、透明度、填充方式，也不做自定义界面 / 内容 CSS。
- 背景色只作用于阅读页，PDF 页面 canvas 仍保持白底，仅外围背景跟随。
