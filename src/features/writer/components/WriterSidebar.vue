<script setup lang="ts">
import { computed } from 'vue'

import type { FolderScope } from '@/features/writer/composables/useWriterWorkspace'
import type { DocumentFolder, DocumentSummary } from '@/types/app'

const props = defineProps<{
  folders: DocumentFolder[]
  documents: DocumentSummary[]
  activeFolder: FolderScope
  showTrash: boolean
  activeDocumentId: string | null
  loading: boolean
}>()

const emit = defineEmits<{
  selectFolder: [scope: FolderScope]
  toggleTrash: []
  openDocument: [id: string]
  createDocument: []
  createFolder: [name: string, parentId: string | null]
  renameFolder: [id: string, name: string]
  deleteFolder: [id: string]
  restoreDocument: [id: string]
  purgeDocument: [id: string]
}>()

interface FolderRow extends DocumentFolder {
  depth: number
}

const folderRows = computed<FolderRow[]>(() => {
  const build = (parentId: string | null, depth: number, visited: Set<string>): FolderRow[] => {
    const children = props.folders
      .filter((folder) => folder.parentId === parentId && !visited.has(folder.id))
      .sort((a, b) => a.sortOrder - b.sortOrder || a.name.localeCompare(b.name, 'zh-CN'))

    return children.flatMap((folder) => {
      const nextVisited = new Set(visited)
      nextVisited.add(folder.id)
      return [
        { ...folder, depth },
        ...build(folder.id, depth + 1, nextVisited),
      ]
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
</script>

<template>
  <aside class="flex w-72 shrink-0 flex-col border-r border-line bg-sidebar">
    <div class="flex items-center gap-2 border-b border-line px-3 py-3">
      <button
        type="button"
        class="flex-1 rounded-md bg-accent px-3 py-1.5 text-xs font-medium text-on-accent transition hover:opacity-90"
        @click="emit('createDocument')"
      >
        新建文档
      </button>
      <button
        type="button"
        class="rounded-md border border-line px-2.5 py-1.5 text-xs text-ink/60 transition hover:bg-surface-muted hover:text-ink"
        title="新建文件夹"
        @click="promptCreateFolder(null)"
      >
        + 文件夹
      </button>
    </div>

    <div class="min-h-0 flex-1 overflow-y-auto px-2 py-2">
      <button
        type="button"
        class="flex w-full items-center rounded px-2 py-1.5 text-left text-sm transition"
        :class="folderButtonClass('all')"
        @click="emit('selectFolder', 'all')"
      >
        全部文档
      </button>
      <button
        type="button"
        class="flex w-full items-center rounded px-2 py-1.5 text-left text-sm transition"
        :class="folderButtonClass('ungrouped')"
        @click="emit('selectFolder', 'ungrouped')"
      >
        未分组
      </button>

      <div class="mt-2 space-y-0.5">
        <div
          v-for="folder in folderRows"
          :key="folder.id"
          class="group flex items-center rounded transition"
          :class="folderButtonClass(folder.id)"
        >
          <button
            type="button"
            class="min-w-0 flex-1 truncate px-2 py-1.5 text-left text-sm"
            :style="{ paddingLeft: `${8 + folder.depth * 14}px` }"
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

      <button
        type="button"
        class="mt-3 flex w-full items-center rounded px-2 py-1.5 text-left text-sm transition"
        :class="showTrash ? 'bg-surface-muted text-ink' : 'text-ink/65 hover:bg-surface-muted hover:text-ink'"
        @click="emit('toggleTrash')"
      >
        回收站
      </button>

      <div class="my-3 border-t border-line" />

      <div v-if="loading" class="px-2 py-4 text-xs text-ink/40">正在加载…</div>
      <div v-else-if="documents.length === 0" class="px-2 py-4 text-xs leading-relaxed text-ink/40">
        {{ showTrash ? '回收站为空。' : '这个分类下还没有文档。' }}
      </div>
      <ul v-else class="space-y-1">
        <li v-for="document in documents" :key="document.id">
          <div
            class="group rounded-md border transition"
            :class="
              activeDocumentId === document.id
                ? 'border-accent/40 bg-surface'
                : 'border-transparent hover:bg-surface-muted'
            "
          >
            <button
              type="button"
              class="block w-full px-2.5 py-2 text-left"
              @click="emit('openDocument', document.id)"
            >
              <div class="truncate text-sm font-medium text-ink">
                {{ document.title }}
              </div>
              <div v-if="document.preview" class="mt-0.5 line-clamp-1 text-xs text-ink/45">
                {{ document.preview }}
              </div>
              <div class="mt-1 flex items-center gap-2 text-[10px] text-ink/35">
                <span>{{ document.wordCount }} 字</span>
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
  </aside>
</template>
