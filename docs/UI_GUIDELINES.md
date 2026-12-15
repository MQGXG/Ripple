# 界面规范与设计 Token

> 状态：V1.0
> 读者：前端、设计
> 上游：[BRAND.md](BRAND.md)、[FRONTEND.md](FRONTEND.md)
> 下游：无

## 1. 设计风格

**Editorial Design（编辑式设计）+ Minimal Desktop UI（极简桌面界面）。**

参考方向：现代编辑部、数字图书馆、专业写作工作室，而不是传统办公软件。

目标：

- 清晰的信息层级。
- 舒适的长时间阅读体验。
- 稳定、易理解的导航。
- 低干扰的写作环境。
- 阅读、笔记与写作之间自然衔接。

## 2. 整体布局

1. **顶部标题栏**：自绘 32px 标题栏，左侧品牌、居中当前页面标题、右侧窗口控制；不设全局搜索入口与「当前工作区」字段。
2. **左侧导航**：稳定的功能入口。
3. **主内容区**：书库、阅读器、笔记或编辑器。
4. **辅助面板**：目录、批注、笔记、属性，按需显示。

主窗口标题栏由 `src/app/components/WindowTitleBar.vue` 自绘，高 32px：左侧品牌标识，右侧最小化 / 最大化 / 关闭。背景用 `bg-canvas`、边框用 `border-line`、悬停用 `bg-surface-muted`、关闭悬停用 `bg-danger`，不写死色值，自动跟随浅色 / 深色 / 皮肤。拖动区使用 `data-tauri-drag-region="deep"`，按钮等可交互元素自动排除；双击标题栏切换最大化。

左侧导航展开态依次为观澜 / 阅读 / 写作，细分隔线后是搜索 / 统计 / 任务 / 设置，侧栏底部另有「知微 · 精读与笔记」文字链接。最近阅读、高亮、摘录作为页内区域，不单独占一级入口。

**侧栏不写功能分组标题**（「工作台」「工具」「管理」等后台式语汇）。分组只用间距与细分隔线表达；文案语域遵循 `BRAND.md` 第 5 节，用产品场景词，不用 SaaS 后台 / 效率工具的分类词。全大写、拉开字距、低对比度的 eyebrow 小标属于同一类后台语汇，不用于导航分组。

底部：侧栏折叠 / 收起 / 隐藏控件，以及「知微 · 精读与笔记」文字链接。

阅读器与编辑器沿用同一套全局导航，避免页面切换时产品体验断裂。

## 3. 组件规范

| 组件     | 规范                                                                                                                                               |
| -------- | -------------------------------------------------------------------------------------------------------------------------------------------------- |
| 按钮     | 统一使用 `src/components/ui/Button.vue`；变体 `primary` / `secondary` / `ghost` / `danger`，尺寸 `xs` / `sm` / `md`；链接按钮用 `buttonVariants()` |
| 卡片     | 统一使用 `src/components/ui/Card.vue`，不在页面重复写边框与表面色                                                                                  |
| 输入框   | 统一使用 `src/components/ui/Field.vue`，支持单行与多行                                                                                             |
| 错误提示 | 统一使用 `src/components/ui/ErrorBanner.vue`                                                                                                       |
| 瞬时提示 | 统一使用 `src/components/ui/NoticeHost.vue` 与 `src/composables/useNotice.ts`；不在页面里自己写 `ref` + `setTimeout`                               |
| 空状态   | 统一使用 `src/components/ui/EmptyState.vue`                                                                                                        |
| 页头     | 统一使用 `src/components/ui/PageHeader.vue`                                                                                                        |
| 书籍封面 | 统一使用 `src/features/library/components/BookCover.vue`                                                                                           |
| 弹窗     | 简洁、明确层级                                                                                                                                     |
| 侧边栏   | 固定宽度、低对比度背景                                                                                                                             |
| 分割线   | 细线、浅灰                                                                                                                                         |
| 图标     | 统一线性图标，必要时使用填充                                                                                                                       |
| 正文     | 中文优先系统字体，英文使用现代无衬线字体                                                                                                           |

品牌展示字体不直接用于正文编辑区域。正文优先保证阅读舒适度和系统兼容性。

### 3.1 提示消息

按“消息类型”固定位置，不把所有提示塞进同一种形态：

| 类型             | 位置                                | 形态                         | 生命周期                       |
| ---------------- | ----------------------------------- | ---------------------------- | ------------------------------ |
| 瞬时操作反馈     | 主窗标题栏下方居中，阅读页顶栏下方  | `NoticeHost` 胶囊条          | 成功 2.5s / 信息 3s / 错误 6s  |
| 任务进度         | 页面内状态区或底部状态栏附近        | 页面已有进度文案 / 覆盖层    | 任务期间常驻，完成后转一次提示 |
| 页面级错误       | 页面顶部                            | `ErrorBanner`                | 常驻，下一次成功后清除         |
| 表单 / 字段错误  | 字段下方                            | 内联小字                     | 随输入清除                     |
| 保存状态、字数   | 状态栏                              | 纯文字                       | 不消失                         |
| 删除 / 恢复确认  | 对话框                              | 确认弹窗                     | 用户决策后关闭                 |

- 调用方式：`notify.success()`、`notify.info()`、`notify.error()`；连续操作传同一个 `key` 复用一条提示。
- 长文案或需要用户读完的提示传 `{ duration: 0 }` 常驻，由用户手动关闭。
- 同一窗口最多同时显示 3 条；悬停暂停倒计时，点击 × 可关闭。
- 提示层只拦截自身区域，不阻塞页面与工具栏操作；错误提示使用 `role="alert"`，其余使用 `role="status"`。
- 文案写清结果与对象，例如「已导出到 C:\…」；不要在错误里只写「操作失败」。
- 控件级就地反馈不弹全局提示：复制路径时按钮短暂显示「已复制」，查找替换结果显示在面板内；全局提示只用于跨区域、需要用户注意的操作结果。
- 没有产生变更的操作（例如排版时没有空段落可整理）用 `notify.info()`，不要套用成功样式。
- 提示消息不参与业务状态：业务数据仍由页面或 store 持有。

## 4. 动效

- 页面切换：短暂淡入。
- 侧边栏：轻微滑动。
- 弹窗：淡入与轻微缩放。
- 阅读进度：平滑变化。
- 保存状态：轻量提示，不使用大型成功弹窗。

动效帮助用户理解状态，而不是持续吸引注意力。

已落地实现：`tokens.css` 提供 `--duration-*` 与 `--ease-*`；共享组件统一引用，按钮具备悬停 / 按压 / 焦点 / 加载四态；弹窗可用 `.ui-dialog-enter`；页面切换由 `main > :first-child` 做纯 opacity 淡入（不用 `transform`，避免给阅读器与写作页的 `fixed` 浮层创建新的包含块）；`prefers-reduced-motion` 下统一关闭动效。

## 5. Design Token

颜色集中在两个文件：

- `src/styles/tokens.css`：原语、语义与深色模式变量。
- `src/styles/main.css`：用 `@theme inline` 映射成 Tailwind 工具类。

### 5.1 原语、语义与高亮

```text
原语：
--ripple-ivory / --ripple-ink / --ripple-teal / --ripple-mist / --ripple-stone

语义：
--ripple-canvas       页面底色
--ripple-text         主文字
--ripple-accent       强调色
--ripple-muted        次表面 / 分区
--ripple-border       边框与分割线
--ripple-surface      卡片表面
--ripple-on-accent    强调色上的文字
--ripple-danger       危险文字
--ripple-danger-soft  危险浅底
--ripple-danger-border 危险边框
--ripple-sidebar      侧栏底色
--ripple-pdf          PDF 外围底色

高亮：
--ripple-highlight-yellow / green / blue / pink
```

### 5.2 Tailwind 映射

```css
@theme inline {
  --color-canvas: var(--ripple-canvas);
  --color-surface: var(--ripple-surface);
  --color-surface-muted: var(--ripple-muted);
  --color-line: var(--ripple-border);
  --color-accent: var(--ripple-accent);
  --color-on-accent: var(--ripple-on-accent);
  --color-danger: var(--ripple-danger);
  --color-danger-soft: var(--ripple-danger-soft);
  --color-danger-border: var(--ripple-danger-border);
  --color-sidebar: var(--ripple-sidebar);
  --color-pdf: var(--ripple-pdf);
}
```

页面使用 `bg-canvas`、`bg-surface`、`bg-surface-muted`、`text-ink`、`text-accent`、`border-line`、`text-danger` 等语义工具类。旧别名 `ivory / teal / mist / stone` 仍保留映射，但新代码不再使用。

### 5.3 使用规则

- 不在页面写裸十六进制颜色。
- 不使用 Tailwind 默认调色板（`bg-red-50`、`text-red-700` 等）。
- 不使用旧品牌别名（`bg-teal`、`bg-ivory`、`border-stone` 等）。
- 按钮、卡片、输入框、错误提示、瞬时提示、空状态、页头统一使用共享组件。
- `pnpm check:theme` 会扫描 `src` 并阻断上述违规。

新增页面检查：

- 在浅色、深色和至少一套皮肤下各看一次。
- 页面没有自己的背景色、卡片边框、按钮色；全部来自 token 与共享组件。
- 如果新增阅读表面（iframe / canvas / 文本层），必须说明主题如何注入。
- 提交前运行 `pnpm check:theme` 与 `pnpm build`。

允许的例外：

- `src/styles/tokens.css` 与 `src/theme/highlightColors.ts` 的色值定义。
- `src/features/reader/services/pdfReader.ts` 的 PDF 页面画布 `bg-white`，因为 PDF 页面本身应保持白底。

### 5.4 深色模式

`tokens.css` 已包含 `[data-theme='dark']` 的语义值。设置页「外观」提供浅色 / 深色 / 跟随系统，切换方式：

```ts
document.documentElement.dataset.theme = 'dark'
```

主题偏好经 `settings_set` 写入 `app_settings` 的 `ui.appearance`（主题、皮肤与背景浓度同键）；旧 `ripple.appearance` localStorage 键只用于一次性迁移。应用 UI 已经可以随 token 切换；主窗口使用自绘标题栏并直接读取语义 token，独立阅读窗仍通过 `getCurrentWindow().setTheme()` 同步窗口主题。阅读器使用独立的 `ui.reader.preferences` 与阅读配色：阅读页根节点用 `data-reader-theme` 重放全套语义 token，再由 `readerPaletteCssVars()` 覆盖阅读配色，EPUB iframe 注入样式，TXT / Markdown 直接应用，PDF 外围跟随且页面保持白底。术语高亮色从阅读页根节点读取，避免全局深色主题配独立浅色纸面时出现混搭。码字台使用独立的 `ui.writer.view` 外观模式与 `src/theme/writerPalettes.ts` 稿纸配色，独立模式下由 `writerPaletteCssVars()` 在**写作页根节点**局部覆盖语义 token（工具栏、目录侧栏、设置抽屉与对话框都在这一层内），不影响应用外壳。两处的浮层次级表面、危险色、阴影基色与选区色由 `src/theme/chromeVars.ts` 的 `chromePaletteVars()` 从本页纸色统一推导，避免浮层与正文混搭。浮层容器统一带 `.chrome-scope`（定义在 `main.css`），把 `--ripple-canvas / --ripple-surface / --ripple-muted / --ripple-text / --ripple-border / --ripple-accent / --ripple-on-accent / --ripple-sidebar` 重映射到 `--ripple-chrome*` 专用 token，因此浮层与侧栏的不透明度可独立于正文纸面变化；跟随设置 · 外观时页面不注入本页 token，浮层与正文直接继承应用外观，不需要额外的应用外壳基准副本。

### 5.5 圆角与阴影

圆角与阴影已 token 化，定义在 `src/styles/tokens.css`，深色模式单独覆盖阴影值：

- 圆角：`--radius-xs / sm / md / lg / xl / full`。
- 阴影：`--shadow-sm / md / lg` 与 `--shadow-focus`；浅色由 `--ripple-ink` 混合派生，深色覆盖为纯黑混合。
- 这些变量不映射为 Tailwind 工具类，组件只引用 `main.css` 的语义类：卡片 `.ui-surface`、输入框 `.ui-field`、主按钮 `.ui-btn-primary`、悬浮卡片 `.ui-surface-interactive`、封面链接 `.ui-cover-link`。
- 皮肤只改背景，不改圆角与阴影；阴影随浅色 / 深色切换。

### 5.6 皮肤与背景

- 皮肤清单在 `src/theme/skins.ts`，当前包含宣纸、水墨云烟、竹影清风、千里江山。
- `src/theme/useAppearance.ts` 负责主题、皮肤、系统深色监听、背景样式与侧栏透明度。
- 皮肤背景应用到 `App.vue` 根节点；侧栏在皮肤模式下使用半透明背景，卡片继续使用 `bg-surface/60` 让底纹透出。
- 当前预设底纹是项目内原创 SVG（`src/assets/skins/`），不使用参考项目素材。
- 自定义背景图已接入：设置页「皮肤」提供「自定义」卡片，可选择 PNG / JPG / WebP（≤ 10 MB），图片经后端校验后托管到 `library/backgrounds/`，并应用到 `App.vue` 根节点。自定义背景允许替换与移除；移除或恢复默认会清理资料库中的旧图。遮罩颜色来自 `--ripple-canvas`，遮罩强度来自语义变量 `--appearance-scrim`（由 `useAppearance` 写到 html 内联值），不写死 rgba；设置页「外观」的「背景浓度」滑块（10%–90%，默认 50%）只作用于自定义背景图，预设皮肤保持原有纸纹浓度。写作台不再叠加第二层页级遮罩，避免自定义背景图实际可见度过低。码字台另有自己的背景图（写作设置「更多 → 背景图」），同样托管在 `library/backgrounds/`，但由 `ui.writer.background` 与 `writer_background_*` 专用命令维护；亮 / 暗两侧独立选图，透明度、填充与模糊由 `src/theme/backgroundLayer.ts` 与阅读器共用同一套绘制规则。
- 三处作用域的关系：设置·外观是应用外壳的主题与色值来源；阅读器与码字台各有独立配色，都能选择跟随或独立。两侧的「外观分类」都是一个大类二选一，统管主题色、浮层、侧边栏与背景图四项：跟随设置 · 外观时四项纯镜像应用外观，本页不注入颜色、不提供逐项覆盖；独立时四项都归本页，阅读器需再选浅色 / 深色，码字台由稿纸色明暗推导背景槽位。阅读器独立配色包含稿纸配色、自定义背景色与不透明度（5%–100%）、自定义正文色、浮层 / 侧边栏颜色与不透明度；码字台独立配色包含稿纸配色、自定义稿纸底色与浓度（20%–100%）、自定义正文色、浮层 / 侧边栏颜色与不透明度（`ui.writer.view` 同键）。三处背景图各自独立：设置 · 外观（`ui.appearance.background`）、阅读器（`reader.background` + 按书键）、码字台（`ui.writer.background`）；跟随时阅读器直接使用应用背景图并叠加与「背景浓度」同源的纸色遮罩，独立时只用本页背景图（无图则纯纸色）。两套独立配色互不影响，也不写回 `ui.appearance`。
- 浮层（顶栏、底栏、目录侧栏、设置面板、选区浮条、各类对话框）只在独立大类下有自己的颜色来源：`ui.reader.preferences` / `ui.writer.view` 的 `chromeColor` / `sidebarColor`（留空从本页纸色派生，非法值归一化为空）与 `chromeOpacity` / `sidebarOpacity`（0%–100%，默认 100%）。浮层容器带 `chrome-scope`，由 `chromePaletteVars()` 从本页纸色派生文字、边框、强调色、危险色与 `--ripple-chrome-sidebar`；0% 时浮层只剩文字与边框，背景图可完全透出，且不作用于正文纸面。跟随设置 · 外观时不注入本页 token，浮层与正文一起继承应用外观。模态对话框、全屏快读与加载遮罩不接 `chrome-scope`，保持本页配色与不透明表面。应用外壳左侧栏始终是第三套作用域，只跟随设置·外观。
- 背景图启用时，主窗口页面根容器（书库、码字台、备忘录、排序页、写作工作台）使用透明或低不透明度表面；标题栏、写作工具栏、窗口级侧栏与状态栏使用半透明 `canvas` / `sidebar`，让背景贯穿整个主窗口。侧栏使用约 50% 底色、不叠加模糊，保证背景图清晰可见；弹窗与卡片仍保持较高不透明度以保证可读性；阅读页默认使用独立阅读背景；「外观分类 = 跟随设置 · 外观」时阅读器直接使用应用外观背景图，并叠加与「背景浓度」同源的纸色遮罩；切到「独立」后只用阅读器自己的背景图（无图则纯纸色）。
- 皮肤只影响应用界面；阅读页与独立配色下的码字台各用自己的配色，不强制继承皮肤。码字台选「独立配色」时写作页根节点使用不透明或按浓度半透明的稿纸色，是有意的例外，不属于「背景图启用时根容器保持透明」的约束。
- EPUB iframe、TXT / Markdown 正文、PDF 外围都已分别处理；PDF 页面内容默认保持白底。
- 主窗口标题栏由前端自绘并跟随语义 token；独立阅读窗仍由 Tauri 窗口主题同步。WebView2 默认右键菜单已拦截，F12 保留在开发模式。

### 5.7 阅读器配色

- 阅读配色在 `src/theme/readerPalettes.ts`，码字台稿纸配色在 `src/theme/writerPalettes.ts`，两者与应用皮肤分开、彼此也不共用数据。
- 阅读预设：宣纸、青禾、墨色、雪白；每套包含亮色 / 暗色两侧。稿纸预设：宣纸、青禾、夜墨、雪白。
- 阅读页 / 码字台根节点分别带上 `data-reader-theme` / `data-writer-theme`（浅 / 深侧），由 `tokens.css` 的共用选择器把整套语义 token、书册材质、阴影与 `color-scheme` 重放在这一层；独立配色时 `readerPaletteCssVars()` / `writerPaletteCssVars()` 再局部覆盖 `--ripple-canvas`、`--ripple-text`、`--ripple-accent` 等本页配色与 `--ripple-chrome*` 浮层派生值，不改变应用其他页面。跟随设置 · 外观时只保留正文底色，不注入本页 token，正文、术语色与浮层都继承应用外观。取色路径仍只有 `tokens.css` 一处。
- 自定义背景色用 `deriveCustomBackgroundPalette()` 合成后推导正文色；自定义正文色用 `deriveCustomTextPalette()` 重推次要文字、标题与边框，两者可叠加，选择预设配色会同时清掉。
- EPUB 由 `ReaderAdapter.setReaderStyle()` 注入 iframe；TXT / Markdown 使用同一套排版值；PDF 外围跟随背景，canvas 页面保持白底。
- 高亮色跟随阅读配色，不再固定使用一套 hex。

### 5.8 阅读器浮层

- 阅读页顶栏、底栏是正文之上的浮层，不占文档流；默认固定，`chromePinned` 可切换为自动隐藏。
- 自动隐藏时，顶部/底部保留触发区；鼠标移入边缘即唤出，不在正文顶部常驻「工具栏」按钮。键盘操作仍可直接使用阅读快捷键。
- 目录、书签、高亮、阅读设置面板在浮层可见时从顶栏下方开始，底部贴合底栏上沿，不留额外内缩；不能覆盖顶栏。
- 面板与浮层统一使用 `bg-canvas/95`、`border-line`、`backdrop-blur`，并带 `chrome-scope` 类，随阅读配色与浮层不透明度变化；外观分类为「跟随设置 · 外观」时浮层直接继承应用外观，正文与浮层同源；切到「独立」后可在「Aa → 配色」里单独设置浮层颜色与不透明度。
- 浮层层级：正文 0，触发区 20，侧栏 20，顶栏/底栏 30，选区浮条 40，对话框 50–70，全局提示层 80（只由 `NoticeHost` 使用）；不要在业务组件里各自写更大的 `z-index`。
- 阅读侧栏宽 320px，默认实色 `bg-canvas`；带 `chrome-scope` 后由「侧边栏不透明度」控制浓度（与浮层分开），0% 时只剩文字与边框，背景图从侧栏后方透出。模态对话框、全屏快读与加载遮罩不接 `chrome-scope`，保持不透明。目录、书签、标注使用同一套页签、空状态和底部计数。
- 侧栏页签单行横向滚动、不换行；长内容页签（标注 / 摘录 / 笔记）的列表卡片近似等高：正文 `line-clamp-3` + 最小高度，备注 / 标签 / 批注移到点击式详情态，不用 hover 浮层承载内容或编辑（移开即消失与可编辑冲突，且 fixed 浮层会盖正文、键盘 / 触屏不可达）。详情态留在侧栏内，可滚动、可编辑、可返回列表。
- 长列表复用 `useScrollBatch` 分批渲染与 `[content-visibility:auto]`，并配页内筛选；上千条时优先解决「找得到」，不靠 hover 预览或无限滚动堆 DOM。
- 选区浮条使用 `position: fixed` 和视口坐标，贴着选区显示；空间不足自动翻到下方。
- 顶栏、底栏与选区浮条的操作按钮统一用 `ReaderIcon.vue` 线性图标，配 `title` 悬浮说明与 `aria-label` 无障碍名称；开关状态用 `aria-pressed` 表达，不靠颜色单独传达。`Aa` 作为通用排版符号保留。More 菜单、侧栏与设置面板的菜单项 / 表单操作保留文字，图标化会损失可读性。
- 阅读设置按「排版 / 字体 / 阅读 / 配色 / 背景」分页，页签使用线性图标 + 文字；滑杆、开关、分段选项复用共享小控件，不逐页重写。设置项不得只放图标不放文字。
- 左侧阅读侧栏与右侧阅读设置面板都可拖动内侧边缘或聚焦分隔条后用 ← / → 调整宽度；宽度限制在最小 / 最大之间并写入 `localStorage`（侧栏 `ripple.reader.sidebar.width` 260–480px，默认 320；设置面板 `ripple.reader.settings.width` 280–480px，默认 336）。页签区使用 3×2 紧凑网格，6 个页签全部可见，不再横向溢出。
- 侧栏内卡片动作统一为图标按钮（查看全文、回到原文、编辑、删除）并配 `title` 与 `aria-label`；摘录 / 标注 / 笔记的操作入口位置保持一致，删除统一放在卡片动作行。

### 5.9 写作页与编辑器表面（M4 已接入）

- 章节写作页是全屏工作台，隐藏全局导航；通过「返回码字台」回到作品库。
- 写作页为「左目录 + 中正文 + 右设置 / 版本抽屉」；目录可折叠，顶部提供「目录」开关。
- 左目录顶部为「章节 / 大纲 / 角色 / 伏笔」标签，四个页签均已接入；新增页签不得用禁用占位冒充完成，未实现的功能不显示可点击的空面板。
- 顶部只保留一行可横向滚动的工具栏，文档级操作放在右端；导航与文档动作使用「线性图标 + 10px 文字」按钮，正文格式使用 18px 线性图标，不混用文字符号。章节标题位于正文版心上方，与正文共用 `--writer-content-width`。行宽 520–4000px，默认 1400px；大于窗口宽度时自动铺满并保留最小边距；旧 760px 默认值自动升级。
- 「更多」抽屉只放已实现开关：系统时间、隐藏底部信息栏、实时码字速度、目录自动定位、码字反馈，以及外观分类（跟随设置 · 外观 / 独立配色）与独立模式下的稿纸配色、自定义稿纸底色、纸色浓度、自定义正文色、浮层 / 侧边栏颜色与不透明度；屏幕常亮、摸鱼提醒、章节拆分与稿费统计不显示假开关。跟随设置 · 外观时四项纯镜像应用外观，不显示本页颜色与透明度控件；背景图分区显示「取设置 · 外观」说明。「背景图」在独立模式下可控制码字台自己的两张图（亮 / 暗侧）。码字反馈的音效与特效必须使用语义 token 或用户本地颜色，不写裸 hex；特效由用户主动开启，系统「减少动态效果」时缩短动画时长但不要直接隐藏。
- 未选择章节时使用淡化的文档图标和一句提示，不使用大面积空状态卡片。
- 稿纸横线由行高生成，颜色取 `--ripple-border` 的透明混合，支持实线与虚线；独立配色时该变量由写作页根节点局部覆盖，横线随稿纸配色变化。不要写裸 hex 或默认调色板色。
- 编辑器正文、标题、引用块、代码块、分割线、链接、图片、选区与光标都必须在浅色、深色和至少一套皮肤下检查。
- 工具栏保持低干扰；保存状态用轻量文字或小图标，不使用大型成功弹窗。
- 图片最大宽度受正文页宽约束，不撑破布局；空文档使用占位提示。
- 专注模式隐藏目录、工具栏与右侧抽屉，保留状态栏作为退出入口；不得隐藏所有导航后无法退出。
- 检查 100%–175% 缩放，尤其是三栏在最小窗口下的宽度与工具栏横向溢出。
- 编辑器内容样式优先使用语义 token；不得引入 Tailwind Typography 或写裸 hex。

### 5.10 码字台

- 码字台是作品卡片墙，卡片封面比例固定 3:4；无封面时使用竖排书名占位，不生成假图片、不使用裸色值。
- 作品卡片墙与排序页共用 `main.css` 的 `.cover-grid`（`repeat(auto-fill, minmax(min(100%, 170px), 220px))`）：单卡宽度收敛在 170–220px，列数随内容区宽度自动增减。窗口放大时增加列数而不是放大封面；左侧栏展开 / 收起 / 隐藏时按实际内容宽度自动补位，不出现卡片忽大忽小。
- 卡片只显示已有数据：作品名、作者、卷数、章数、总字数；未实现的大纲字数、云同步状态不显示。
- 作品弹窗使用语义 token，标题必填并显示字数计数；封面选择或拖入只接受 PNG / JPG / WebP，拖拽经过封面区域时显示强调色描边与「松开设为封面」提示。
- 作品回收站与章节回收站分开；作品软删除后章节保留。
- 作品分组与作品卡片使用同一套卡片比例；分组卡片显示名称与作品数，不伪造封面图。
- 隐藏用「已隐藏」标签表达，不用降低整体透明度让用户误以为禁用；批量模式必须有明确的已选数量与退出入口。
- 导出作品只写一个 Markdown 文件，超过 5 MB 或 500 章时明确提示，不静默截断。
- 导出作品支持单文件与分章文件夹；分章导出必须让用户选择目录，不能写到资料库内部。
- 作品彻底删除必须二次确认，并在确认文案中说明封面、章节图片和版本都会删除。
- 「作品排序」页只做拖拽排序；拖动中显示插入位置，松开鼠标保存，不改变作品内容或最近更新时间。
- 码字台拖拽导入只接受 `.md` / `.markdown` / `.txt`；EPUB / PDF 仍提示去书库导入，不能伪装成已支持。
- 写作页左侧栏与右侧面板（写作设置、全文搜索、查找替换、版本历史）都可拖动内侧分隔条或聚焦后用 ← / → 调整宽度，宽度钳制后写入 `localStorage`：左侧栏 240–420px（默认 288），写作设置 280–440px（默认 320），全文搜索 / 查找替换 260–480px（默认 320），版本历史 260–560px（默认 288）。
- 侧栏按钮优先使用线性图标并配 `title` / `aria-label`；同一新建动作只保留一个入口（伏笔页签的新建由伏笔面板搜索栏右侧的 `＋` 提供，页签头部不重复放置）；章节 `⋯` 菜单不再重复「新建章节」。
- 码字台和章节页共用「观澜 / 无邪 / 知微 / 游艺」外壳，不新增独立导航体系。

### 5.11 书籍封面

- 书库封面 `BookCover.vue` 与码字台作品封面 `WriterWorkCover.vue` 共用 `main.css` 的 `.book` 语义类，不各自造一套封面样式。
- 一本书由三段横向排布：`.book__spine`（布面书脊，圆弧受光与上下环带）、`.book__face`（封面纸面，斜向光影与内框）、`.book__pages`（页口，细密页线）。不使用 3D transform，缩放、深浅模式与皮肤下形状保持一致。
- 书脊布色由书名散列到 `--book-cloth-0…3` 四套低饱和国风色（`data-tone`）；其余材质取 `tokens.css` 的 `--book-face* / --book-ticket / --book-page* / --book-ink* / --book-rule / --book-gild / --book-edge / --book-shadow*`，浅色与深色各一套，组件里不写裸色值。
- 无封面时使用竖排宋体题签（`.book__ticket`）占位，中文书名最多 8 字并加省略号，非中文显示首字母；真实封面只铺在 `.book__face` 内，不覆盖书脊与页口，也不叠内框。
- 格式角标放在书脊上，作者落款放在封面右下；阅读进度由页口从底部着色表达（`.book__read`），百分比仍在卡片下方文字显示，不把进度条浮在封面上。
- `.book` 用 `container-type: inline-size` 让题签字号随封面宽度缩放；小于 84px 时由 `@container` 收敛细节。`.book` 是叶子容器，内部没有 `fixed` 浮层，悬浮位移与容器查询不会给阅读器 / 写作页浮层建立新的包含块。
- 书库网格视图与码字台卡片墙共用 `.cover-grid`，封面随卡片宽度在 170–220px 区间内缩放；题签字号由 `clamp(...cqw)` 封顶，窗口放大时不会出现封面无限膨胀而文字比例失调。
- 悬浮时书本轻微上浮并加深落地影，只用于解释可点击状态；`prefers-reduced-motion` 由全局规则降级。

### 5.12 搜索结果页

- `/search` 用「左侧目录 + 右侧分段结果流」，`lg:grid-cols-[180px_minmax(0,1fr)]`，**不是三栏等宽 grid，也不做主从预览**。目录 + 正文是书的结构，宽屏留白变成导航；左栏只有短标签，不会把长摘要挤成灰片。
- 目录按产品语汇的 **5 个入口**（写作章节 / 备忘录 / 角色 / 书库 / 摘录与笔记）+「全部」组织，共 6 个带计数的导航项；选中态用 `border-accent/40` + `bg-accent/10` + `text-accent`，配 `aria-pressed`。不写全大写 eyebrow 或「管理 / 工具」类后台语汇。7 个后端 `kind` 由前端映射归到这些入口，描述、目录、段头口径一致。
- `sticky` 放在左侧 grid item **自身**并配 `self-start`；放在子元素上会因 item 高度只有内容高度而在滚动一小段后被带走。窄窗口（`< lg`）目录变为横向 chips，仍是同一套 DOM，Tab 顺序与视觉顺序一致。
- 右侧按入口分段，段头显示入口名与该段总条数；分段只切 `visibleItems`，段头数字不受分批渲染影响。结果行统一为「类别图标 + 标题 + 命中数 + 精确类别名 + 两行摘要 + 箭头」，摘要限宽 `max-w-[72ch]`，命中词用 `<mark>` 与 `bg-accent/15`，按纯文本分片渲染，不用 `v-html`。
- 键盘 ↑ ↓ 选中、Enter 打开、Esc 清空；选中行用 `bg-accent/10` 与 `data-search-active`，不只靠颜色传达状态（选中项同时是焦点导航目标）。
- 长列表复用 `useScrollBatch`（首屏 30 条 + 滚动追加 + 显式「继续显示」按钮），行加 `[content-visibility:auto]` 与 `[contain-intrinsic-size:auto_88px]`；不因结果总量增大而一次性挂载全部 DOM。分段是嵌套 `v-for`，`v-memo` 与 `vue/valid-v-memo` 冲突，不在此处使用。
- 每类结果上限与 Rust `MAX_LIMIT` 对齐（50），触及上限时给出「换个更具体的词能看到更多」的提示，不伪装成已穷尽。
- **空态是「检索台」，不是居中的空白屏**：输入框不套第二层卡片容器（避免框中框）；空态与结果态共用同一个 `lg:grid-cols-[180px_minmax(0,1fr)]` 骨架，左目录始终在位，输入后不跳变。空态目录不带计数、点击变为**预选范围**，右侧列出 5 个入口「能搜到什么」并可直接点选预选 + 聚焦输入框；不用大面积居中空状态卡片承载全部信息。
- 颜色只用语义 token；浅色 / 深色 / 至少一套皮肤与 100%–175% 缩放下检查目录换行、段头与长标题截断。

### 5.13 精读与笔记（知微）

- `/zhiwei` 的摘录与笔记共用与 `/search` 相同的**索引栏 + 限宽内容流**语言：`lg:grid-cols-[180px_minmax(0,1fr)]`，左侧 sticky 标签索引（全部标签 + 各标签计数，配 `aria-pressed`），右侧宽内容流；窄窗口（`< lg`）索引变横向 chips，仍是同一套 DOM。
- **不用等宽卡片网格**：`grid-cols-2 / 3` 行等高，最长条目会决定整行高度，短条目留下大片空白；摘录正文上限 2 万字、备注 4 千字，没有截断时一条就能撑破整行。
- 列表条目是**近似等高摘要**：正文 `line-clamp-3` + `max-w-[76ch]` + `break-words` + 最小高度，行加 `[content-visibility:auto]` 与 `[contain-intrinsic-size:auto_148px]`（笔记 `auto_140px`）；标签、备注、被引用于等补充信息只在元信息行给提示，不进列表卡片。
- 点击条目进入**侧栏式详情态**（留在同一页面、不盖正文、键盘可达）：不限行全文、备注、标签编辑、被引用于 / 引用摘录、回到原文、编辑 / 删除与返回列表。详情态只存 id、内容从当前列表派生，筛选或删除后不留过期快照；不做 hover 浮层承载内容或编辑。
- 工具条收敛为一行（搜索框 + 书籍筛选 + 计数 + 全选 / 导出 / 新建 + 清除筛选），批量操作条只在选中时出现；标签筛选从横向 chips 移到左索引栏，不在顶部叠多层。
- 长列表复用 `useScrollBatch`（首屏 20 条 + 滚动追加），数据接口 `limit: 200` 是硬上限，达到时明确写出「仅显示最近 200 条」，不伪装成已穷尽。

## 6. 可访问性

- 正文对比度不低于 4.5:1；大字号不低于 3:1。
- 焦点态必须可见，使用 `--color-accent` 作为聚焦边框或焦点环。`main.css` 对 `button / a / input / textarea / select / [tabindex]` 统一提供 `:focus-visible` 轮廓；`.ui-field` 与所有 `input[type='search']` 使用自己的边框/`--shadow-focus` 焦点环并排除全局轮廓（unlayered 规则优先于 Tailwind utilities，必须显式排除，否则叠成双环）。
- 搜索输入框统一归一化原生外观：`main.css` 关闭 `input[type='search']` 的 `-webkit-appearance: searchfield` 与 `::-webkit-search-cancel-button`，避免 WebView2 额外绘制不受语义 token 控制的系统蓝 X 和装饰；清空入口由页面提供，不自绘第二个清除按钮。每个搜索框必须保留一处可见焦点态（`focus:border-accent` / `focus:ring` / 容器 `focus-within`），由 `tests/frontend/search-input-native-appearance.test.ts` 静态守卫。
- 不只用颜色传达状态，配合图标或文字。
- 键盘可达：所有主要操作有快捷键或 Tab 路径。

## 7. 缩放与像素

- 支持 100%、125%、150%、175% 系统缩放。
- 1 物理像素分割线需按 DPR 计算。
- 在真实 Windows 窗口尺寸与缩放下检查，不只看设计稿。
