<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'

import ContextMenu from '@/components/ui/ContextMenu.vue'
import SidebarResizeHandle from '@/components/ui/SidebarResizeHandle.vue'
import TextPromptDialog from '@/components/ui/TextPromptDialog.vue'
import { useContextMenu, type ContextMenuItem } from '@/components/ui/useContextMenu'
import { useDragSort } from '@/composables/useDragSort'
import { useResizableWidth } from '@/composables/useResizableWidth'
import WriterNavIcon from '@/features/writer/components/WriterNavIcon.vue'
import { useWriterSidebarFolds } from '@/features/writer/composables/useWriterSidebarFolds'
import type { FolderScope } from '@/features/writer/composables/useWriterWorkspace'
import type { DocumentFolder, DocumentSummary } from '@/types/app'

const props = defineProps<{
  folders: DocumentFolder[]
  documents: DocumentSummary[]
  activeFolder: FolderScope
  activeDocumentId: string | null
  loading: boolean
  autoLocate?: boolean
  searchQuery: string
  tab: 'chapters' | 'outline' | 'characters' | 'foreshadows'
}>()

const emit = defineEmits<{
  selectFolder: [scope: FolderScope]
  openTrash: []
  openDocument: [id: string]
  createDocument: []
  createOutline: []
  importChapters: []
  exportChapters: []
  createFolder: [name: string, parentId: string | null]
  renameFolder: [id: string, name: string]
  deleteFolder: [id: string]
  reorderDocuments: [orderedIds: string[]]
  exportDocument: [document: DocumentSummary]
  renameDocument: [document: DocumentSummary]
  mergeExportDocument: [document: DocumentSummary]
  historyDocument: [document: DocumentSummary]
  deleteDocument: [document: DocumentSummary]
  'update:searchQuery': [value: string]
  'update:tab': [value: 'chapters' | 'outline' | 'characters' | 'foreshadows']
}>()

const SIDEBAR_MIN_WIDTH = 240
const SIDEBAR_MAX_WIDTH = 420
const {
  width: sidebarWidth,
  resizing,
  onPointerDown: onResizePointerDown,
  onNudge: onResizeNudge,
} = useResizableWidth({
  storageKey: 'ripple.writer.sidebar.width',
  defaultWidth: 288,
  min: SIDEBAR_MIN_WIDTH,
  max: SIDEBAR_MAX_WIDTH,
  side: 'left',
})

function tabClass(tab: 'chapters' | 'outline' | 'characters' | 'foreshadows'): string {
  return props.tab === tab
    ? 'border-accent text-ink'
    : 'border-transparent text-ink/55 hover:text-ink'
}

interface FolderRow extends DocumentFolder {
  depth: number
  hasChildren: boolean
}

const folds = useWriterSidebarFolds()
const menuOpen = ref(false)
const root = ref<HTMLElement | null>(null)
const chapterMenu = useContextMenu()
const chapterMenuTarget = ref<DocumentSummary | null>(null)

interface FolderDialogState {
  mode: 'create' | 'rename'
  parentId: string | null
  folder: DocumentFolder | null
}

const folderDialog = ref<FolderDialogState | null>(null)

const folderDialogTitle = computed(() => {
  const dialog = folderDialog.value
  if (!dialog) return ''

  if (dialog.mode === 'rename') {
    return dialog.folder?.parentId ? '重命名文件夹' : '重命名分卷'
  }

  return dialog.parentId ? '新建子文件夹' : '新建分卷'
})

const folderDialogInitial = computed(() => folderDialog.value?.folder?.name ?? '')

const chapterMenuItems: ContextMenuItem[] = [
  { id: 'open', label: '打开' },
  { id: 'export', label: '导出章节' },
  { id: 'rename', label: '重命名' },
  { id: 'mergeExport', label: '合并导出章节' },
  { id: 'history', label: '章节历史' },
  { id: 'delete', label: '删除章节', danger: true },
]

const DOC_ROW_HEIGHT = 56
const OVERSCAN = 6

const listViewport = ref<HTMLElement | null>(null)
const scrollTop = ref(0)
const viewportHeight = ref(0)
let listObserver: ResizeObserver | null = null

const searchText = computed({
  get: () => props.searchQuery,
  set: (value: string) => emit('update:searchQuery', value),
})
const searchActive = computed(() => props.searchQuery.trim().length > 0)
const totalHeight = computed(() => props.documents.length * DOC_ROW_HEIGHT)

/** 只渲染视口附近的章节，长作品不再一次性生成上千个 DOM 节点。 */
const visibleDocuments = computed(() => {
  const height = viewportHeight.value || 600
  const start = Math.max(0, Math.floor(scrollTop.value / DOC_ROW_HEIGHT) - OVERSCAN)
  const end = Math.min(
    props.documents.length,
    Math.ceil((scrollTop.value + height) / DOC_ROW_HEIGHT) + OVERSCAN,
  )

  return props.documents.slice(start, end).map((document, index) => ({
    document,
    top: (start + index) * DOC_ROW_HEIGHT,
  }))
})

const dragSort = useDragSort<DocumentSummary>({
  items: computed(() => props.documents),
  getId: (document) => document.id,
  scope: () =>
    `documents:work:${props.documents[0]?.workId ?? 'unknown'}:folder:${props.activeFolder}`,
  canDrag: () => !searchActive.value,
  onReorder: (orderedIds) => emit('reorderDocuments', orderedIds),
})

onMounted(() => {
  updateViewportHeight()

  if (typeof ResizeObserver !== 'undefined' && listViewport.value) {
    listObserver = new ResizeObserver(updateViewportHeight)
    listObserver.observe(listViewport.value)
  }
})

onBeforeUnmount(() => {
  listObserver?.disconnect()
  listObserver = null
})

function updateViewportHeight() {
  viewportHeight.value = listViewport.value?.clientHeight ?? 0
}

function onListScroll(event: Event) {
  scrollTop.value = (event.currentTarget as HTMLElement).scrollTop
}

/** 拖拽靠近列表上下边缘时自动滚动，虚拟列表下也能拖到视口外。 */
function onListDragOver(event: DragEvent) {
  if (!dragSort.draggingId.value || !listViewport.value) return

  const rect = listViewport.value.getBoundingClientRect()
  const edge = 40

  if (event.clientY < rect.top + edge) {
    listViewport.value.scrollTop -= 16
  } else if (event.clientY > rect.bottom - edge) {
    listViewport.value.scrollTop += 16
  }
}

watch(
  () => [props.activeFolder, props.searchQuery],
  () => {
    scrollTop.value = 0
    if (listViewport.value) listViewport.value.scrollTop = 0
  },
)

watch(
  () => props.activeDocumentId,
  async (id) => {
    if (!id || !props.autoLocate) return
    await nextTick()

    const index = props.documents.findIndex((document) => document.id === id)
    const viewport = listViewport.value
    if (index < 0 || !viewport) return

    const top = index * DOC_ROW_HEIGHT
    const bottom = top + DOC_ROW_HEIGHT

    if (top < viewport.scrollTop) {
      viewport.scrollTop = top
    } else if (bottom > viewport.scrollTop + viewport.clientHeight) {
      viewport.scrollTop = bottom - viewport.clientHeight
    }
  },
)

const folderRows = computed<FolderRow[]>(() => {
  const build = (parentId: string | null, depth: number, visited: Set<string>): FolderRow[] => {
    const children = props.folders
      .filter((folder) => folder.parentId === parentId && !visited.has(folder.id))
      .sort((a, b) => a.sortOrder - b.sortOrder || a.name.localeCompare(b.name, 'zh-CN'))

    return children.flatMap((folder) => {
      const nextVisited = new Set(visited)
      nextVisited.add(folder.id)
      const childRows = build(folder.id, depth + 1, nextVisited)
      const row: FolderRow = { ...folder, depth, hasChildren: childRows.length > 0 }

      // 折叠只隐藏后代，文件夹自身仍保留在列表中。
      return folds.isCollapsed(folder.id) ? [row] : [row, ...childRows]
    })
  }

  return build(null, 0, new Set())
})

function folderButtonClass(scope: FolderScope): string {
  return props.activeFolder === scope
    ? 'bg-surface-muted text-ink'
    : 'text-ink/65 hover:bg-surface-muted hover:text-ink'
}

function promptCreateFolder(parentId: string | null) {
  menuOpen.value = false
  folderDialog.value = { mode: 'create', parentId, folder: null }
}

function promptRenameFolder(folder: DocumentFolder) {
  folderDialog.value = { mode: 'rename', parentId: folder.parentId, folder }
}

function submitFolder(name: string) {
  const dialog = folderDialog.value
  folderDialog.value = null
  if (!dialog) return

  if (dialog.mode === 'create') {
    emit('createFolder', name, dialog.parentId)
    return
  }

  if (!dialog.folder || name === dialog.folder.name) return
  emit('renameFolder', dialog.folder.id, name)
}

function confirmDeleteFolder(folder: DocumentFolder) {
  const label = folder.parentId ? '文件夹' : '分卷'
  if (window.confirm(`删除${label}「${folder.name}」？其中的文档会移动到未分组。`)) {
    emit('deleteFolder', folder.id)
  }
}

function formatDate(value: string): string {
  const date = new Date(value)
  return Number.isNaN(date.getTime())
    ? value
    : date.toLocaleDateString('zh-CN', { month: '2-digit', day: '2-digit' })
}

function formatCount(value: number): string {
  return value.toLocaleString('zh-CN')
}

function createDocument() {
  menuOpen.value = false
  emit('createDocument')
}

function triggerImportChapters() {
  menuOpen.value = false
  emit('importChapters')
}

function triggerExportChapters() {
  menuOpen.value = false
  emit('exportChapters')
}

function openTrash() {
  menuOpen.value = false
  emit('openTrash')
}

/** 章节右键菜单。 */
function openChapterMenu(event: MouseEvent, document: DocumentSummary) {
  chapterMenuTarget.value = document
  chapterMenu.openAt(event, chapterMenuItems)
}

function onChapterMenuSelect(id: string) {
  const target = chapterMenuTarget.value
  if (!target) return

  if (id === 'open') emit('openDocument', target.id)
  if (id === 'export') emit('exportDocument', target)
  if (id === 'rename') emit('renameDocument', target)
  if (id === 'mergeExport') emit('mergeExportDocument', target)
  if (id === 'history') emit('historyDocument', target)
  if (id === 'delete') emit('deleteDocument', target)
}
</script>

<template>
  <aside
    ref="root"
    class="chrome-scope relative flex shrink-0 flex-col border-r border-line bg-sidebar"
    :class="{ 'select-none': resizing }"
    :style="{ width: `${sidebarWidth}px`, maxWidth: '100vw' }"
  >
    <div class="relative border-b border-line">
      <div class="flex items-end gap-0.5 px-2 pt-1.5">
        <button
          type="button"
          class="border-b-2 px-2 py-2 text-xs font-medium"
          :class="tabClass('chapters')"
          @click="emit('update:tab', 'chapters')"
        >
          章节
        </button>
        <button
          type="button"
          class="border-b-2 px-2 py-2 text-xs font-medium"
          :class="tabClass('outline')"
          @click="emit('update:tab', 'outline')"
        >
          大纲
        </button>
        <button
          type="button"
          class="border-b-2 px-2 py-2 text-xs font-medium"
          :class="tabClass('characters')"
          @click="emit('update:tab', 'characters')"
        >
          角色
        </button>
        <button
          type="button"
          class="border-b-2 px-2 py-2 text-xs font-medium"
          :class="tabClass('foreshadows')"
          @click="emit('update:tab', 'foreshadows')"
        >
          伏笔
        </button>

        <div
          v-if="tab === 'chapters'"
          class="ml-auto flex items-center gap-0.5 pb-0.5"
        >
          <button
            type="button"
            class="flex h-7 w-7 items-center justify-center rounded text-ink/45 transition hover:bg-surface-muted hover:text-ink"
            title="新建章节"
            aria-label="新建章节"
            @click="createDocument"
          >
            <WriterNavIcon name="plus" />
          </button>
          <button
            type="button"
            class="flex h-7 w-7 items-center justify-center rounded text-ink/45 transition hover:bg-surface-muted hover:text-ink"
            title="更多"
            aria-label="更多"
            @click="menuOpen = !menuOpen"
          >
            <WriterNavIcon name="more" />
          </button>
        </div>
        <div
          v-else-if="tab === 'outline'"
          class="ml-auto flex items-center gap-0.5 pb-0.5"
        >
          <button
            type="button"
            class="flex h-7 w-7 items-center justify-center rounded text-ink/45 transition hover:bg-surface-muted hover:text-ink"
            title="新建大纲"
            aria-label="新建大纲"
            @click="emit('createOutline')"
          >
            <WriterNavIcon name="plus" />
          </button>
        </div>
      </div>

      <button
        v-if="menuOpen"
        type="button"
        class="fixed inset-0 z-20 cursor-default"
        aria-label="关闭菜单"
        @click="menuOpen = false"
      />
      <div
        v-if="menuOpen"
        class="absolute right-2 top-10 z-30 w-32 rounded-md border border-line bg-surface py-1 text-xs shadow-lg"
      >
        <button
          type="button"
          class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
          @click="promptCreateFolder(null)"
        >
          新建分卷
        </button>
        <button
          type="button"
          class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
          @click="triggerImportChapters"
        >
          导入
        </button>
        <button
          type="button"
          class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
          @click="triggerExportChapters"
        >
          导出
        </button>
        <button
          type="button"
          class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
          @click="openTrash"
        >
          回收站
        </button>
      </div>
    </div>

    <div v-if="tab === 'chapters'" class="shrink-0 px-2 pt-2">
      <div class="max-h-72 space-y-0.5 overflow-y-auto">
        <button
          type="button"
          class="flex w-full items-center rounded px-2 py-1.5 text-left text-[13px] transition"
          :class="folderButtonClass('all')"
          @click="emit('selectFolder', 'all')"
        >
          全部文档
        </button>
        <button
          type="button"
          class="flex w-full items-center rounded px-2 py-1.5 text-left text-[13px] transition"
          :class="folderButtonClass('ungrouped')"
          @click="emit('selectFolder', 'ungrouped')"
        >
          未分组
        </button>

        <div
          v-for="folder in folderRows"
          :key="folder.id"
          class="group flex items-center rounded transition"
          :class="folderButtonClass(folder.id)"
        >
          <button
            v-if="folder.hasChildren"
            type="button"
            class="ml-1 flex h-6 w-5 shrink-0 items-center justify-center rounded text-ink/40 transition hover:bg-surface-muted hover:text-ink"
            :title="folds.isCollapsed(folder.id) ? '展开' : '折叠'"
            :aria-label="folds.isCollapsed(folder.id) ? '展开' : '折叠'"
            @click.stop="folds.toggle(folder.id)"
          >
            <WriterNavIcon
              name="chevron-right"
              class="h-3 w-3 transition-transform"
              :class="folds.isCollapsed(folder.id) ? '' : 'rotate-90'"
            />
          </button>
          <span v-else class="ml-1 w-5 shrink-0" />
          <button
            type="button"
            class="min-w-0 flex-1 truncate px-2 py-1.5 text-left text-[13px]"
            :style="{ paddingLeft: `${folder.depth * 14}px` }"
            :title="folder.name"
            @click="emit('selectFolder', folder.id)"
          >
            {{ folder.name }}
            <span class="text-[10px] text-ink/35">{{ folder.documentCount }}</span>
          </button>
          <div class="mr-1 hidden shrink-0 items-center gap-0.5 group-hover:flex group-focus-within:flex">
            <button
              type="button"
              class="rounded p-0.5 text-ink/40 hover:bg-surface-muted hover:text-ink"
              title="新建子文件夹"
              aria-label="新建子文件夹"
              @click.stop="promptCreateFolder(folder.id)"
            >
              <WriterNavIcon name="plus" class="h-3.5 w-3.5" />
            </button>
            <button
              type="button"
              class="rounded p-0.5 text-ink/40 hover:bg-surface-muted hover:text-ink"
              title="重命名"
              aria-label="重命名"
              @click.stop="promptRenameFolder(folder)"
            >
              <WriterNavIcon name="edit" class="h-3.5 w-3.5" />
            </button>
            <button
              type="button"
              class="rounded p-0.5 text-danger/70 hover:bg-danger-soft hover:text-danger"
              :title="folder.parentId ? '删除文件夹' : '删除分卷'"
              :aria-label="folder.parentId ? '删除文件夹' : '删除分卷'"
              @click.stop="confirmDeleteFolder(folder)"
            >
              <WriterNavIcon name="trash" class="h-3.5 w-3.5" />
            </button>
          </div>
        </div>
      </div>

      <div class="my-2 border-t border-line" />

      <label class="mb-1 block">
        <input
          v-model="searchText"
          type="search"
          class="w-full rounded border border-line bg-canvas px-2 py-1 text-xs text-ink outline-none placeholder:text-ink/30 focus:border-accent"
          placeholder="搜索章节"
        />
      </label>
    </div>

    <div
      v-if="tab === 'chapters'"
      ref="listViewport"
      class="min-h-0 flex-1 overflow-y-auto px-2 pb-2"
      @scroll="onListScroll"
      @dragover="onListDragOver"
    >
      <div v-if="loading" class="px-2 py-4 text-xs text-ink/40">正在加载…</div>
      <div v-else-if="documents.length === 0" class="px-2 py-4 text-xs leading-relaxed text-ink/40">
        {{ searchActive ? '没有匹配的章节。' : '这个分类下还没有章节。' }}
      </div>
      <ul v-else class="relative" :style="{ height: `${totalHeight}px` }">
        <li
          v-for="{ document, top } in visibleDocuments"
          :key="document.id"
          class="absolute inset-x-0"
          :style="{ top: `${top}px`, height: `${DOC_ROW_HEIGHT}px` }"
        >
          <div
            :data-document-id="document.id"
            class="group relative h-full cursor-grab rounded-md transition active:cursor-grabbing"
            :class="[
              activeDocumentId === document.id
                ? 'bg-surface text-ink shadow-sm ring-1 ring-accent/25'
                : 'text-ink/75 hover:bg-surface-muted',
              dragSort.draggingId.value === document.id ? 'opacity-40' : '',
              dragSort.overId.value === document.id ? 'ring-1 ring-accent/60' : '',
            ]"
            draggable="true"
            @contextmenu.prevent="openChapterMenu($event, document)"
            @dragstart="dragSort.onDragStart($event, document)"
            @dragover="dragSort.onDragOver($event, document)"
            @dragleave="dragSort.onDragLeave(document)"
            @drop="dragSort.onDrop($event, document)"
            @dragend="dragSort.onDragEnd"
          >
            <span
              v-if="activeDocumentId === document.id"
              class="absolute bottom-1.5 left-0 top-1.5 w-0.5 rounded-full bg-accent"
            />
            <button
              type="button"
              class="block h-full w-full px-2.5 py-1.5 text-left"
              @click="emit('openDocument', document.id)"
            >
              <div class="truncate text-[13px] font-medium">{{ document.title }}</div>
              <div class="mt-0.5 flex items-center gap-1.5 text-[10px] text-ink/35">
                <span>{{ formatCount(document.wordCount) }} 字</span>
                <span>·</span>
                <span>{{ formatDate(document.updatedAt) }}</span>
              </div>
            </button>
          </div>
        </li>
      </ul>
    </div>

    <div v-else class="min-h-0 flex-1">
      <slot v-if="tab === 'outline'" name="outline" />
      <slot v-else-if="tab === 'characters'" name="characters" />
      <slot v-else name="foreshadows" />
    </div>

    <ContextMenu
      :open="chapterMenu.open.value"
      :x="chapterMenu.x.value"
      :y="chapterMenu.y.value"
      :items="chapterMenuItems"
      :width="144"
      @select="onChapterMenuSelect"
      @close="chapterMenu.close"
    />

    <TextPromptDialog
      :open="folderDialog !== null"
      :title="folderDialogTitle"
      :initial-value="folderDialogInitial"
      :placeholder="folderDialogTitle"
      @confirm="submitFolder"
      @close="folderDialog = null"
    />

    <SidebarResizeHandle
      side="left"
      :width="sidebarWidth"
      :min="SIDEBAR_MIN_WIDTH"
      :max="SIDEBAR_MAX_WIDTH"
      label="调整写作侧栏宽度"
      @start="onResizePointerDown"
      @nudge="onResizeNudge"
    />
  </aside>
</template>
