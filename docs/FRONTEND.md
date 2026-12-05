# 前端模块设计

> 状态：V1.0 基线
> 读者：前端开发
> 上游：[ARCHITECTURE.md](ARCHITECTURE.md)、[IPC_API.md](IPC_API.md)
> 下游：[UI_GUIDELINES.md](UI_GUIDELINES.md)

## 1. 页面结构

```text
AppShell
├─ Sidebar
│  ├─ Library（书库）
│  ├─ Recent（最近阅读）
│  ├─ Highlights（高亮）
│  ├─ Excerpts（摘录）
│  ├─ Notes（笔记）
│  ├─ Documents（文档）
│  └─ Settings（设置）
├─ Topbar
│  ├─ Breadcrumb
│  ├─ GlobalSearch
│  └─ WindowControls
└─ MainView
   ├─ LibraryPage
   ├─ BookDetailPage
   ├─ TasksPage
   ├─ ReaderPage
   ├─ WriterPage
   ├─ KnowledgePage
   ├─ SearchPage
   └─ SettingsPage
```

最终导航名称与视觉层级在 UI 设计阶段调整，以上是功能结构基线。品牌模式命名见 [BRAND.md](BRAND.md)。

## 2. Pinia Store 划分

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
