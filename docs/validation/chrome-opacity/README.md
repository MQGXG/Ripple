# 浮层、侧栏与外观分类验证

> 状态：**待真机冒烟**（自动化门禁已通过；token 派生、面板交互、跟随纯镜像与旧字段迁移均由单元测试覆盖）。

## 范围

阶段 2e：阅读器与写作页的外观收敛为「一个大类二选一」，统管主题色、浮层、侧边栏与背景图四项，并补齐浮层 / 侧栏的自定义颜色与独立不透明度。

- `ui.reader.preferences` 使用 `appearanceMode`（`follow` / `independent`）+ `appearanceSide`（`light` / `dark`），删除 `paletteMode`、`chromeTone` 与 `inheritAppearanceBackground`；旧 `paletteMode` 数据迁移为 `independent` + 对应明暗侧。
- `ui.writer.view` 使用 `appearanceMode`，删除 `followAppearanceBackground` 与 `chromeTone`。
- 两侧新增 `chromeColor` / `sidebarColor`（`string | null`，空值从本页配色派生）与 `chromeOpacity` / `sidebarOpacity`（0%–100%，默认 100%，0% 等于无颜色）。
- 跟随设置 · 外观是纯镜像：四项完全取应用外观（主题、皮肤、背景浓度、自定义图片），本页不注入颜色，也不提供逐项覆盖。
- 独立：四项都归本页；阅读器需再选浅色 / 深色，写作页由稿纸色明暗推导背景槽位。
- 浮层容器带 `.chrome-scope`（`src/styles/main.css`），把 `--ripple-canvas` / `--ripple-surface` / `--ripple-muted` / `--ripple-text` / `--ripple-border` / `--ripple-accent` / `--ripple-on-accent` / `--ripple-sidebar` 重映射到 `--ripple-chrome*`。
- 独立时由 `chromePaletteVars()` 从本页纸色派生浮层值；跟随时不注入本页 token，浮层与正文一起继承应用外观。
- 模态对话框、全屏快读与加载遮罩不接 `chrome-scope`，保持不透明。

## 实现要点

- `chromePaletteVars()` 只输出浮层 token，正文 `--ripple-canvas` / `--ripple-surface` / `--ripple-text` 保持不透明；`readerPaletteCssVars()` / `writerPaletteCssVars()` 同时写正文与浮层两套值。
- 阅读器跟随时 `readerThemeVars` 只返回正文底色，正文色板取 `src/theme/appPalette.ts` 的应用主题色，背景图取应用背景并使用与 `appearanceScrim` 同源的遮罩；独立时只使用本页配色与阅读器背景图（无图则纯纸色）。
- 写作页跟随时根节点样式为空，背景由应用外壳绘制；独立时注入 `writerPaletteCssVars()` + 纸色层，只使用 `ui.writer.background`。
- 写作页背景层不再遮挡目录侧栏与状态栏：中部容器、工具栏、简化顶栏与状态栏补 `relative`，浮层参与定位绘制。
- 面板文案随大类切换：跟随时说明四项都取设置 · 外观，独立时才显示配色、自定义背景 / 正文色、浮层与侧栏颜色 / 不透明度控件。

## 待验证清单（真机）

- Windows，`pnpm tauri dev`，WebView2，浅色 / 深色 / 预设皮肤 + 100–175% 缩放。
- 阅读器「配色 → 外观分类」：跟随时主题色、浮层、侧栏、背景图是否随应用主题 / 皮肤 / 背景浓度 / 自定义图片同步变化；切到独立后是否完全不受应用浅深色与背景影响。
- 独立时明暗侧切换、4 套阅读配色、自定义背景色与正文色是否生效；浮层 / 侧栏颜色选择器与「恢复派生色」是否正确，不透明度 100% / 50% / 0% 三档下顶栏、底栏、目录侧栏、设置面板、选区浮条、段落浮条、自动滚动条是否同步变化，0% 时文字、图标、边框是否仍可辨认。
- 写作页「更多 → 外观」：跟随时是否不显示本页颜色与透明度控件、背景图分区是否显示「取设置 · 外观」说明；独立时稿纸配色、自定义底色 / 浓度 / 正文色、浮层 / 侧栏颜色与不透明度是否生效。
- 开启应用外观背景图或本页背景图后，降低不透明度时背景图是否透出、模糊与遮罩是否自然；正文与术语色是否仍跟随当前大类。
- 码字台背景图开启时，目录侧栏与状态栏是否显示在背景层之上（不被图片盖住），工具栏与设置抽屉是否可点。
- 重启应用后两个不透明度与自定义颜色是否持久化；旧 `paletteMode` / `chromeTone` / `inheritAppearanceBackground` / `followAppearanceBackground` 设置升级后外观是否按迁移规则落地。
