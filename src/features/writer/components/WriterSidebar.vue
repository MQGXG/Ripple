<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'

import ContextMenu from '@/components/ui/ContextMenu.vue'
import { useContextMenu, type ContextMenuItem } from '@/components/ui/useContextMenu'
import { useWriterSidebarFolds } from '@/features/writer/composables/useWriterSidebarFolds'
import type { FolderScope } from '@/features/writer/composables/useWriterWorkspace'
import type { DocumentFolder, DocumentSummary } from '@/types/app'

const props = defineProps<{
  folders: DocumentFolder[]
  documents: DocumentSummary[]
  activeFolder: FolderScope
  showTrash: boolean
  activeDocumentId: string | null
  loading: boolean
  autoLocate?: boolean
}>()

const emit = defineEmits<{
  selectFolder: [scope: FolderScope]
  setTrash: [value: boolean]
  openDocument: [id: string]
  createDocument: []
  createFolder: [name: string, parentId: string | null]
  renameFolder: [id: string, name: string]
  deleteFolder: [id: string]
  restoreDocument: [id: string]
  purgeDocument: [id: string]
  reorderDocuments: [orderedIds: string[]]
  exportDocument: [document: DocumentSummary]
  renameDocument: [document: DocumentSummary]
  deleteDocument: [document: DocumentSummary]
}>()

interface FolderRow extends DocumentFolder {
  depth: number
  hasChildren: boolean
}

const folds = useWriterSidebarFolds()
const menuOpen = ref(false)
const root = ref<HTMLElement | null>(null)
const draggingId = ref<string | null>(null)
const dragOverId = ref<string | null>(null)
const chapterMenu = useContextMenu()
const chapterMenuTarget = ref<DocumentSummary | null>(null)

const chapterMenuItems: ContextMenuItem[] = [
  { id: 'open', label: '打开' },
  { id: 'export', label: '导出章节' },
  { id: 'rename', label: '重命名' },
  { id: 'delete', label: '删除章节', danger: true },
]

watch(
  () => props.activeDocumentId,
  async (id) => {
    if (!id || !props.autoLocate) return
    await nextTick()
    const target = root.value?.querySelector<HTMLElement>(
      `[data-document-id="${CSS.escape(id)}"]`,
    )
    target?.scrollIntoView({ block: 'nearest' })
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
  return props.activeFolder === scope && !props.showTrash
    ? 'bg-surface-muted text-ink'
    : 'text-ink/65 hover:bg-surface-muted hover:text-ink'
}

function promptCreateFolder(parentId: string | null) {
  menuOpen.value = false
  const name = window.prompt(parentId ? '新建子文件夹名称' : '新建文件夹名称')
  if (!name?.trim()) return
  emit('createFolder', name.trim(), parentId)
}

function promptRenameFolder(folder: DocumentFolder) {
  const name = window.prompt('重命名文件夹', folder.name)
  if (!name?.trim() || name.trim() === folder.name) return
  emit('renameFolder', folder.id, name.trim())
}

function confirmDeleteFolder(folder: DocumentFolder) {
  if (window.confirm(`删除文件夹「${folder.name}」？其中的文档会移动到未分组。`)) {
    emit('deleteFolder', folder.id)
  }
}

function confirmPurge(document: DocumentSummary) {
  if (window.confirm(`彻底删除「${document.title}」？此操作不可恢复。`)) {
    emit('purgeDocument', document.id)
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

function openTrash() {
  menuOpen.value = false
  emit('setTrash', true)
}

function backToDocuments() {
  emit('setTrash', false)
}

/** 章节右键菜单：回收站内不提供编辑动作。 */
function openChapterMenu(event: MouseEvent, document: DocumentSummary) {
  if (props.showTrash) return
  chapterMenuTarget.value = document
  chapterMenu.openAt(event, chapterMenuItems)
}

function onChapterMenuSelect(id: string) {
  const target = chapterMenuTarget.value
  if (!target) return

  if (id === 'open') emit('openDocument', target.id)
  if (id === 'export') emit('exportDocument', target)
  if (id === 'rename') emit('renameDocument', target)
  if (id === 'delete') emit('deleteDocument', target)
}

function resetDrag() {
  draggingId.value = null
  dragOverId.value = null
}

function onDragStart(event: DragEvent, document: DocumentSummary) {
  if (props.showTrash) return

  draggingId.value = document.id
  dragOverId.value = null

  if (event.dataTransfer) {
    event.dataTransfer.effectAllowed = 'move'
    event.dataTransfer.setData('text/plain', document.id)
  }
}

function onDragOver(event: DragEvent, document: DocumentSummary) {
  if (props.showTrash || !draggingId.value || draggingId.value === document.id) return

  event.preventDefault()
  dragOverId.value = document.id

  if (event.dataTransfer) event.dataTransfer.dropEffect = 'move'
}

function onDragLeave(document: DocumentSummary) {
  if (dragOverId.value === document.id) dragOverId.value = null
}

function onDrop(event: DragEvent, target: DocumentSummary) {
  event.preventDefault()

  const sourceId = draggingId.value
  resetDrag()

  if (!sourceId || sourceId === target.id) return

  const orderedIds = props.documents.map((document) => document.id)
  const from = orderedIds.indexOf(sourceId)
  const to = orderedIds.indexOf(target.id)

  if (from < 0 || to < 0) return

  orderedIds.splice(from, 1)
  orderedIds.splice(to, 0, sourceId)
  emit('reorderDocuments', orderedIds)
}
</script>

<template>
  <aside ref="root" class="flex w-72 shrink-0 flex-col border-r border-line bg-sidebar">
    <div class="relative border-b border-line">
      <div v-if="!showTrash" class="flex items-end gap-0.5 px-2 pt-1.5">
        <button
          type="button"
          class="border-b-2 border-accent px-2 py-2 text-xs font-medium text-ink"
          @click="emit('setTrash', false)"
        >
          章节
        </button>
        <button
          v-for="tab in ['大纲', '角色', '伏笔']"
          :key="tab"
          type="button"
          class="cursor-not-allowed border-b-2 border-transparent px-2 py-2 text-xs text-ink/25"
          disabled
          :title="`${tab}功能后续接入`"
        >
          {{ tab }}
        </button>

        <div class="ml-auto flex items-center gap-0.5 pb-0.5">
          <button
            type="button"
            class="flex h-7 w-7 items-center justify-center rounded text-sm text-ink/45 transition hover:bg-surface-muted hover:text-ink"
            title="新建章节"
            aria-label="新建章节"
            @click="createDocument"
          >
            ＋
          </button>
          <button
            type="button"
            class="flex h-7 w-7 items-center justify-center rounded text-sm text-ink/45 transition hover:bg-surface-muted hover:text-ink"
            title="更多"
            aria-label="更多"
            @click="menuOpen = !menuOpen"
          >
            ⋯
          </button>
        </div>
      </div>

      <div v-else class="flex items-center gap-2 px-3 py-2.5 text-xs">
        <button
          type="button"
          class="rounded px-1.5 py-0.5 text-ink/55 transition hover:bg-surface-muted hover:text-ink"
          @click="backToDocuments"
        >
          ← 章节
        </button>
        <span class="text-ink/20">/</span>
        <span class="font-medium text-ink">回收站</span>
      </div>

      <button
        v-if="menuOpen"
        type="button"
        class="fixed inset-0 z-20 cursor-default"
        aria-label="关闭菜单"
        @click="menuOpen = false"
      />
      <div
        v-if="menuOpen && !showTrash"
        class="absolute right-2 top-10 z-30 w-32 rounded-md border border-line bg-surface py-1 text-xs shadow-lg"
      >
        <button
          type="button"
          class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
          @click="createDocument"
        >
          新建章节
        </button>
        <button
          type="button"
          class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
          @click="promptCreateFolder(null)"
        >
          新建文件夹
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

    <div class="min-h-0 flex-1 overflow-y-auto px-2 py-2">
      <template v-if="!showTrash">
        <div class="space-y-0.5">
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
              class="ml-1 flex h-6 w-5 shrink-0 items-center justify-center rounded text-[10px] text-ink/40 transition hover:bg-surface-muted hover:text-ink"
              :title="folds.isCollapsed(folder.id) ? '展开' : '折叠'"
              @click.stop="folds.toggle(folder.id)"
            >
              {{ folds.isCollapsed(folder.id) ? '▸' : '▾' }}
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
            <div class="mr-1 hidden shrink-0 items-center gap-0.5 group-hover:flex">
              <button
                type="button"
                class="rounded px-1 text-xs text-ink/40 hover:bg-surface-muted hover:text-ink"
                title="新建子文件夹"
                @click.stop="promptCreateFolder(folder.id)"
              >
                +
              </button>
              <button
                type="button"
                class="rounded px-1 text-xs text-ink/40 hover:bg-surface-muted hover:text-ink"
                title="重命名"
                @click.stop="promptRenameFolder(folder)"
              >
                ✎
              </button>
              <button
                type="button"
                class="rounded px-1 text-xs text-danger/70 hover:bg-danger-soft hover:text-danger"
                title="删除文件夹"
                @click.stop="confirmDeleteFolder(folder)"
              >
                ×
              </button>
            </div>
          </div>
        </div>

        <div class="my-2 border-t border-line" />
      </template>

      <div v-if="loading" class="px-2 py-4 text-xs text-ink/40">正在加载…</div>
      <div v-else-if="documents.length === 0" class="px-2 py-4 text-xs leading-relaxed text-ink/40">
        {{ showTrash ? '回收站为空。' : '这个分类下还没有章节。' }}
      </div>
      <ul v-else class="space-y-0.5">
        <li v-for="document in documents" :key="document.id">
          <div
            :data-document-id="document.id"
            class="group relative rounded-md transition"
            :class="[
              activeDocumentId === document.id && !showTrash
                ? 'bg-surface text-ink shadow-sm ring-1 ring-accent/25'
                : 'text-ink/75 hover:bg-surface-muted',
              showTrash ? '' : 'cursor-grab active:cursor-grabbing',
              draggingId === document.id ? 'opacity-40' : '',
              dragOverId === document.id ? 'ring-1 ring-accent/60' : '',
            ]"
            :draggable="!showTrash"
            @contextmenu.prevent="openChapterMenu($event, document)"
            @dragstart="onDragStart($event, document)"
            @dragover="onDragOver($event, document)"
            @dragleave="onDragLeave(document)"
            @drop="onDrop($event, document)"
            @dragend="resetDrag"
          >
            <span
              v-if="activeDocumentId === document.id && !showTrash"
              class="absolute bottom-1.5 left-0 top-1.5 w-0.5 rounded-full bg-accent"
            />
            <button
              type="button"
              class="block w-full px-2.5 py-1.5 text-left disabled:cursor-default"
              :disabled="showTrash"
              @click="emit('openDocument', document.id)"
            >
              <div class="truncate text-[13px] font-medium">{{ document.title }}</div>
              <div class="mt-0.5 flex items-center gap-1.5 text-[10px] text-ink/35">
                <span>{{ formatCount(document.wordCount) }} 字</span>
                <span>·</span>
                <span>{{ formatDate(document.updatedAt) }}</span>
              </div>
            </button>
            <div v-if="showTrash" class="flex gap-1 px-2.5 pb-2">
              <button
                type="button"
                class="rounded px-2 py-0.5 text-xs text-accent hover:bg-surface-muted"
                @click="emit('restoreDocument', document.id)"
              >
                恢复
              </button>
              <button
                type="button"
                class="rounded px-2 py-0.5 text-xs text-danger hover:bg-danger-soft"
                @click="confirmPurge(document)"
              >
                彻底删除
              </button>
            </div>
          </div>
        </li>
      </ul>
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
  </aside>
</template>
