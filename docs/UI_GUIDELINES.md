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

主题偏好目前写入 `localStorage` 的 `ripple.appearance`。应用 UI 已经可以随 token 切换；主窗口使用自绘标题栏并直接读取语义 token，独立阅读窗仍通过 `getCurrentWindow().setTheme()` 同步窗口主题。阅读器使用独立的 `ripple.reader.preferences` 与阅读配色：阅读页局部覆盖语义 token，EPUB iframe 注入样式，TXT / Markdown 直接应用，PDF 外围跟随且页面保持白底。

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
- 自定义背景图已接入：设置页「皮肤」提供「自定义」卡片，可选择 PNG / JPG / WebP（≤ 10 MB），图片经后端校验后托管到 `library/backgrounds/`，并应用到 `App.vue` 根节点。自定义背景允许替换与移除；移除或恢复默认会清理资料库中的旧图。浅色 / 深色下分别叠加更重的纸色 / 深色遮罩，保持正文可读。
- 背景图启用时，主窗口页面根容器（书库、码字台、备忘录、排序页、写作工作台）使用透明或低不透明度表面；标题栏、写作工具栏、窗口级侧栏与状态栏使用半透明 `canvas` / `sidebar`，让背景贯穿整个主窗口。侧栏使用约 50% 底色、不叠加模糊，保证背景图清晰可见；弹窗与卡片仍保持较高不透明度以保证可读性；阅读页默认使用独立阅读背景；「配色模式 = 跟随外观」时可在阅读设置「背景」页开启「使用应用外观背景」（默认开启）继承应用外观背景图，并叠加阅读配色遮罩保证正文可读；本书 / 全局阅读器背景图与「自定义背景色」优先，选择浅色 / 深色时不继承应用背景图。
- 皮肤只影响应用界面；阅读页使用独立阅读配色，不强制继承皮肤。
- EPUB iframe、TXT / Markdown 正文、PDF 外围都已分别处理；PDF 页面内容默认保持白底。
- 主窗口标题栏由前端自绘并跟随语义 token；独立阅读窗仍由 Tauri 窗口主题同步。WebView2 默认右键菜单已拦截，F12 保留在开发模式。

### 5.7 阅读器配色

- 阅读配色在 `src/theme/readerPalettes.ts`，与应用皮肤分开。
- 当前预设：宣纸、青禾、墨色、雪白；每套包含亮色 / 暗色两侧。
- 阅读页根节点通过 `readerPaletteCssVars()` 局部覆盖 `--ripple-canvas`、`--ripple-text`、`--ripple-accent` 等语义 token，不改变应用其他页面。
- EPUB 由 `ReaderAdapter.setReaderStyle()` 注入 iframe；TXT / Markdown 使用同一套排版值；PDF 外围跟随背景，canvas 页面保持白底。
- 高亮色跟随阅读配色，不再固定使用一套 hex。

### 5.8 阅读器浮层

- 阅读页顶栏、底栏是正文之上的浮层，不占文档流；默认固定，`chromePinned` 可切换为自动隐藏。
- 自动隐藏时，顶部/底部保留触发区；鼠标移入边缘即唤出，不在正文顶部常驻「工具栏」按钮。键盘操作仍可直接使用阅读快捷键。
- 目录、书签、高亮、阅读设置面板在浮层可见时从顶栏下方开始，底部贴合底栏上沿，不留额外内缩；不能覆盖顶栏。
- 面板与浮层统一使用 `bg-canvas/95`、`border-line`、`backdrop-blur`，随阅读配色切换。
- 浮层层级：正文 0，触发区 20，侧栏 20，顶栏/底栏 30，选区浮条 40，对话框 50–70，全局提示层 80（只由 `NoticeHost` 使用）；不要在业务组件里各自写更大的 `z-index`。
- 阅读侧栏宽 320px，使用实色 `bg-canvas`，不要用半透明背景盖住正文；目录、书签、标注使用同一套页签、空状态和底部计数。
- 选区浮条使用 `position: fixed` 和视口坐标，贴着选区显示；空间不足自动翻到下方。
- 顶栏、底栏与选区浮条的操作按钮统一用 `ReaderIcon.vue` 线性图标，配 `title` 悬浮说明与 `aria-label` 无障碍名称；开关状态用 `aria-pressed` 表达，不靠颜色单独传达。`Aa` 作为通用排版符号保留。More 菜单、侧栏与设置面板的菜单项 / 表单操作保留文字，图标化会损失可读性。
- 阅读设置按「排版 / 字体 / 阅读 / 配色 / 背景」分页，页签使用线性图标 + 文字；滑杆、开关、分段选项复用共享小控件，不逐页重写。设置项不得只放图标不放文字。

### 5.9 写作页与编辑器表面（M4 已接入）

- 章节写作页是全屏工作台，隐藏全局导航；通过「返回码字台」回到作品库。
- 写作页为「左目录 + 中正文 + 右设置 / 版本抽屉」；目录可折叠，顶部提供「目录」开关。
- 左目录顶部为「章节 / 大纲 / 角色 / 伏笔」标签，四个页签均已接入；新增页签不得用禁用占位冒充完成，未实现的功能不显示可点击的空面板。
- 顶部只保留一行可横向滚动的工具栏，文档级操作放在右端；导航与文档动作使用「线性图标 + 10px 文字」按钮，正文格式使用 18px 线性图标，不混用文字符号。章节标题位于正文版心上方，与正文共用 `--writer-content-width`。行宽 520–4000px，默认 1400px；大于窗口宽度时自动铺满并保留最小边距；旧 760px 默认值自动升级。
- 「更多」抽屉只放已实现开关：系统时间、隐藏底部信息栏、实时码字速度、目录自动定位、码字反馈；屏幕常亮、摸鱼提醒、章节拆分与稿费统计不显示假开关。码字反馈的音效与特效必须使用语义 token 或用户本地颜色，不写裸 hex；特效由用户主动开启，系统「减少动态效果」时缩短动画时长但不要直接隐藏。
- 未选择章节时使用淡化的文档图标和一句提示，不使用大面积空状态卡片。
- 稿纸横线由行高生成，颜色取 `--ripple-border` 的透明混合，支持实线与虚线；不要写裸 hex 或默认调色板色。
- 编辑器正文、标题、引用块、代码块、分割线、链接、图片、选区与光标都必须在浅色、深色和至少一套皮肤下检查。
- 工具栏保持低干扰；保存状态用轻量文字或小图标，不使用大型成功弹窗。
- 图片最大宽度受正文页宽约束，不撑破布局；空文档使用占位提示。
- 专注模式隐藏目录、工具栏与右侧抽屉，保留状态栏作为退出入口；不得隐藏所有导航后无法退出。
- 检查 100%–175% 缩放，尤其是三栏在最小窗口下的宽度与工具栏横向溢出。
- 编辑器内容样式优先使用语义 token；不得引入 Tailwind Typography 或写裸 hex。

### 5.10 码字台

- 码字台是作品卡片墙，卡片封面比例固定 3:4；无封面时使用竖排书名占位，不生成假图片、不使用裸色值。
- 卡片只显示已有数据：作品名、作者、卷数、章数、总字数；未实现的大纲字数、云同步状态不显示。
- 作品弹窗使用语义 token，标题必填并显示字数计数；封面选择只接受 PNG / JPG / WebP。
- 作品回收站与章节回收站分开；作品软删除后章节保留。
- 作品分组与作品卡片使用同一套卡片比例；分组卡片显示名称与作品数，不伪造封面图。
- 隐藏用「已隐藏」标签表达，不用降低整体透明度让用户误以为禁用；批量模式必须有明确的已选数量与退出入口。
- 导出作品只写一个 Markdown 文件，超过 5 MB 或 500 章时明确提示，不静默截断。
- 导出作品支持单文件与分章文件夹；分章导出必须让用户选择目录，不能写到资料库内部。
- 作品彻底删除必须二次确认，并在确认文案中说明封面、章节图片和版本都会删除。
- 「作品排序」页只做拖拽排序；拖动中显示插入位置，松开鼠标保存，不改变作品内容或最近更新时间。
- 码字台拖拽导入只接受 `.md` / `.markdown` / `.txt`；EPUB / PDF 仍提示去书库导入，不能伪装成已支持。
- 码字台和章节页共用「观澜 / 无邪 / 知微 / 游艺」外壳，不新增独立导航体系。

### 5.11 书籍封面

- 书库封面 `BookCover.vue` 与码字台作品封面 `WriterWorkCover.vue` 共用 `main.css` 的 `.book` 语义类，不各自造一套封面样式。
- 一本书由三段横向排布：`.book__spine`（布面书脊，圆弧受光与上下环带）、`.book__face`（封面纸面，斜向光影与内框）、`.book__pages`（页口，细密页线）。不使用 3D transform，缩放、深浅模式与皮肤下形状保持一致。
- 书脊布色由书名散列到 `--book-cloth-0…3` 四套低饱和国风色（`data-tone`）；其余材质取 `tokens.css` 的 `--book-face* / --book-ticket / --book-page* / --book-ink* / --book-rule / --book-gild / --book-edge / --book-shadow*`，浅色与深色各一套，组件里不写裸色值。
- 无封面时使用竖排宋体题签（`.book__ticket`）占位，中文书名最多 8 字并加省略号，非中文显示首字母；真实封面只铺在 `.book__face` 内，不覆盖书脊与页口，也不叠内框。
- 格式角标放在书脊上，作者落款放在封面右下；阅读进度由页口从底部着色表达（`.book__read`），百分比仍在卡片下方文字显示，不把进度条浮在封面上。
- `.book` 用 `container-type: inline-size` 让题签字号随封面宽度缩放；小于 84px 时由 `@container` 收敛细节。`.book` 是叶子容器，内部没有 `fixed` 浮层，悬浮位移与容器查询不会给阅读器 / 写作页浮层建立新的包含块。
- 悬浮时书本轻微上浮并加深落地影，只用于解释可点击状态；`prefers-reduced-motion` 由全局规则降级。

## 6. 可访问性

- 正文对比度不低于 4.5:1；大字号不低于 3:1。
- 焦点态必须可见，使用 `--color-accent` 作为聚焦边框或焦点环。`main.css` 对 `button / a / input / textarea / select / [tabindex]` 统一提供 `:focus-visible` 轮廓；`.ui-field` 使用 `--shadow-focus` 焦点环并排除全局轮廓。
- 不只用颜色传达状态，配合图标或文字。
- 键盘可达：所有主要操作有快捷键或 Tab 路径。

## 7. 缩放与像素

- 支持 100%、125%、150%、175% 系统缩放。
- 1 物理像素分割线需按 DPR 计算。
- 在真实 Windows 窗口尺寸与缩放下检查，不只看设计稿。
