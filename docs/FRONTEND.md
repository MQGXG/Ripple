# 前端模块设计

> 状态：V1.0 基线
> 读者：前端开发
> 上游：[ARCHITECTURE.md](ARCHITECTURE.md)、[IPC_API.md](IPC_API.md)
> 下游：[UI_GUIDELINES.md](UI_GUIDELINES.md)

## 1. 页面结构

```text
AppShell
├─ Sidebar
│  ├─ Home（观澜 · 总览）
│  ├─ Library（阅读 · 无邪）
│  ├─ Writer（写作 · 游艺）
│  ├─ Tasks（任务）
│  └─ Settings（设置 / 关于）
├─ Topbar
│  ├─ Breadcrumb
│  ├─ GlobalSearch（后续接入）
│  └─ WindowControls
└─ MainView
   ├─ HomePage
   ├─ LibraryPage
   ├─ BookDetailPage
   ├─ ReaderPage
   ├─ WriterPage
   ├─ ZhiweiPage（知微摘录 / 笔记，二级入口）
   ├─ TasksPage
   ├─ SettingsPage
   ├─ KnowledgePage（后续）
   └─ SearchPage（后续）
```

当前一级导航收敛为「观澜 / 阅读 / 写作」+「任务 / 设置」。**知微 · 精读**作为阅读器内的标注、摘录工具层，不单独占一级入口；`/zhiwei` 作为最近摘录的二级页面，从左侧栏底部和阅读侧栏进入，支持按书名 / 标签筛选与关键词搜索。运行环境与资料库路径移到设置页，不再占用首页。

主侧栏支持三种状态：展开（完整文字与图标）、收起（64px 图标栏）、隐藏（内容全宽，左侧浮动按钮恢复）。状态写入 `localStorage` 的 `ripple.shell.sidebar`，刷新后保留；图标使用 `AppNavIcon`，颜色跟随当前主题与皮肤。

书库页支持：

- 网格 / 列表视图切换，分别写入 `ripple.library.view`。
- 自定义分组：全部 / 未分组 / 分组标签、创建 / 重命名 / 删除分组，书籍通过卡片菜单移动分组。
- 搜索书名 / 作者，按最近更新、最早更新、最新创建、书名、文件大小排序。
- 卡片点击打开书籍详情浮层，浮层内可继续阅读、跳转编辑页或删除；不再强制跳转详情路由。
- 「导入书籍」按钮与网格加号入口打开文件选择；支持把 EPUB / PDF / TXT / Markdown 直接拖进窗口导入，拖入时显示虚线遮罩。
- 书库卡片使用 `BookCover`，有实际封面时显示封面，否则使用标题占位。
- 书籍详情页与详情浮层支持选择 / 更换 / 移除封面；封面复制到 `library/covers/`，支持 PNG / JPG / WebP，最大 10 MB。

### 1.1 设计 Token 与基础组件

- 颜色只从 `src/styles/tokens.css` 的语义变量取，`src/styles/main.css` 用 `@theme inline` 映射为 Tailwind 工具类。
- 页面使用 `bg-canvas`、`bg-surface`、`text-ink`、`text-accent`、`border-line`、`text-danger` 等语义类。
- 按钮、卡片、输入框、错误提示、空状态、页头统一使用 `src/components/ui/` 下的组件。
- 高亮名称与兜底色在 `src/theme/highlightColors.ts`；阅读器实际高亮色由当前阅读配色的 `highlight` 集合提供。
- 主题与预设皮肤在 `src/theme/useAppearance.ts`、`src/theme/skins.ts`，设置页「外观」切换；偏好经 `settings_set` 写入 `app_settings` 的 `ui.appearance`。
- 阅读排版与阅读配色在 `src/theme/readerPalettes.ts`、`src/features/reader/services/readerPreferences.ts`，偏好经 `settings_set` 写入 `app_settings` 的 `ui.reader.preferences`；阅读页局部覆盖语义 token，不影响应用皮肤。`chromePinned` 控制阅读页顶栏/底栏固定或自动隐藏。
- 启动时由 `src/services/settings.ts` 调用 `settings_get_all` 一次性加载 `ui.` 前缀设置，并把旧 `localStorage` 键迁移到数据库；旧键仅在写入成功后删除。
- 保留在 `localStorage` 的只有 UI 状态：侧栏 `ripple.shell.sidebar`、书库视图/排序/分组、窗口位置、RSVP 面板开关等。
- `pnpm check:theme` 阻断裸 hex、Tailwind 默认调色板与旧品牌别名。
- 新增页面必须同时适配浅色、深色和至少一套皮肤；阅读器新表面要单独处理 iframe/canvas 主题。

最终导航名称与视觉层级在 UI 设计阶段调整，以上是功能结构基线。品牌模式命名见 [BRAND.md](BRAND.md)。

## 2. Pinia Store 划分

> 现状：`main.ts` 已注册 Pinia；`useReaderStore` 已落地，仅发布阅读器跨组件只读上下文（书籍、模式、进度快照），业务逻辑仍在页面与 composable。其余 Store 仍为目标规划。

- `useAppStore`：应用初始化、全局状态。
- `useLibraryStore`：书库列表、筛选与选择状态。
- `useReaderStore`：当前书籍、阅读进度、阅读偏好。
- `useWriterStore`：当前文档、保存状态、编辑器状态。
- `useKnowledgeStore`：摘录、笔记、标签。
- `useSearchStore`：搜索条件、结果和历史。
- `useSettingsStore`：设置数据。

Store 只负责状态和状态动作，不成为业务逻辑的大杂烩。复杂业务调用对应 service。

## 3. 前端 IPC 封装

```ts
// services/ipc/invoke.ts
import { invoke } from '@tauri-apps/api/core'

export async function invokeCommand<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<T> {
  return invoke<T>(command, args)
}
```

```ts
// services/ipc/commands.ts
export const Commands = {
  booksImport: 'books_import',
  booksList: 'books_list',
  documentsCreate: 'documents_create',
  documentsUpdate: 'documents_update',
  searchAll: 'search_all',
} as const
```

各业务模块进一步封装自己的 service，页面不直接拼接命令字符串。

## 4. TypeScript 类型

```ts
export interface Book {
  id: string
  title: string
  authors: string[]
  format: 'epub' | 'pdf' | 'txt' | 'md'
  coverPath?: string
  createdAt: string
  updatedAt: string
}

export type ReaderLocator =
  | { type: 'epub'; cfi: string; href?: string }
  | { type: 'pdf'; page: number; x?: number; y?: number }
  | { type: 'text'; chapter: number; offset: number }

export interface Document {
  id: string
  title: string
  contentJson: Record<string, unknown>
  contentText: string
  updatedAt: string
}
```

前后端字段命名通过序列化规则统一：Rust snake_case、TypeScript camelCase，在 IPC 边界用 `#[serde(rename_all = "camelCase")]` 转换。

## 5. 自动保存 Composable

`useAutoSave` 提供：

- `content`：当前内容。
- `isDirty`：是否存在未保存修改。
- `isSaving`：是否正在保存。
- `lastSavedAt`：最近一次成功保存时间。
- `saveError`：最近一次保存错误。
- `saveNow()`：立即保存。
- `markClean()`：确认当前内容已保存。

实现必须处理 debounce、连续请求、组件卸载、窗口关闭和保存失败。

### 乱序保护

- 维护单调递增的请求序号，只接受最新序号的响应。
- 或使用乐观锁版本号，后端拒绝旧版本写入。
- 保存队列串行执行，避免并发覆盖。

## 6. 目录约定

- `features/` 按业务模块组织前端代码。
- `components/ui/` 只放通用基础组件，不放业务逻辑。
- `services/ipc/` 统一管理 IPC 调用。
- 避免无明确职责的 `common.ts`、`helpers.ts` 或巨型 `utils` 文件。

## 7. 状态边界

- 视图状态留在组件内。
- 跨页面共享状态进 Pinia。
- 服务端数据以 store 缓存 + service 刷新，不在组件里各调各的。
