<script setup lang="ts">
import { computed, onBeforeUnmount, watch } from 'vue'

import type { DocumentFolder } from '@/types/app'

const props = defineProps<{
  open: boolean
  folders: DocumentFolder[]
  currentFolderId?: string | null
}>()

const emit = defineEmits<{
  close: []
  pick: [folderId: string | null]
}>()

interface FolderRow {
  id: string
  name: string
  depth: number
}

/** 按 parentId 展开成层级行，跳过异常数据造成的环。 */
const rows = computed<FolderRow[]>(() => {
  const children = new Map<string | null, DocumentFolder[]>()

  for (const folder of props.folders) {
    const key = folder.parentId ?? null
    const list = children.get(key) ?? []
    list.push(folder)
    children.set(key, list)
  }

  const result: FolderRow[] = []
  const visited = new Set<string>()

  const walk = (parentId: string | null, depth: number) => {
    for (const folder of children.get(parentId) ?? []) {
      if (visited.has(folder.id)) continue
      visited.add(folder.id)
      result.push({ id: folder.id, name: folder.name, depth })
      walk(folder.id, depth + 1)
    }
  }

  walk(null, 0)
  return result
})

function onKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape') emit('close')
}

watch(
  () => props.open,
  (open) => {
    if (open) {
      window.addEventListener('keydown', onKeydown)
      return
    }

    window.removeEventListener('keydown', onKeydown)
  },
  { immediate: true },
)

onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown))

function pick(folderId: string | null) {
  emit('pick', folderId)
}
</script>

<template>
  <div
    v-if="open"
    class="fixed inset-0 z-50 flex items-center justify-center bg-canvas/70 px-6 backdrop-blur-sm"
    @click.self="emit('close')"
  >
    <section
      class="w-full max-w-sm rounded-lg border border-line bg-surface p-5 shadow-xl"
      role="dialog"
      aria-modal="true"
      aria-label="移动到分组"
    >
      <header class="flex items-start justify-between gap-3">
        <div>
          <h2 class="text-base font-semibold text-ink">移动到分组</h2>
          <p class="mt-0.5 text-[11px] leading-relaxed text-ink/45">
            只改变当前章节所属分组，不改变左侧目录的筛选范围。
          </p>
        </div>
        <button
          type="button"
          class="rounded px-1.5 text-xl leading-none text-ink/40 transition hover:bg-surface-muted hover:text-ink"
          title="关闭"
          @click="emit('close')"
        >
          ×
        </button>
      </header>

      <div class="mt-4 max-h-80 space-y-0.5 overflow-y-auto">
        <button
          type="button"
          class="flex w-full items-center justify-between gap-2 rounded px-3 py-2 text-left text-sm transition"
          :class="
            currentFolderId == null
              ? 'bg-surface-muted text-ink'
              : 'text-ink/65 hover:bg-surface-muted hover:text-ink'
          "
          :aria-current="currentFolderId == null ? 'true' : undefined"
          @click="pick(null)"
        >
          <span class="truncate">未分组</span>
          <span v-if="currentFolderId == null" class="text-[10px] text-accent">当前</span>
        </button>

        <button
          v-for="row in rows"
          :key="row.id"
          type="button"
          class="flex w-full items-center justify-between gap-2 rounded px-3 py-2 text-left text-sm transition"
          :class="
            currentFolderId === row.id
              ? 'bg-surface-muted text-ink'
              : 'text-ink/65 hover:bg-surface-muted hover:text-ink'
          "
          :aria-current="currentFolderId === row.id ? 'true' : undefined"
          @click="pick(row.id)"
        >
          <span
            class="flex min-w-0 items-center gap-2"
            :style="{ paddingLeft: `${row.depth * 16}px` }"
          >
            <span class="truncate">{{ row.name }}</span>
            <span class="shrink-0 rounded bg-surface-muted px-1 text-[10px] text-ink/40">
              {{ row.depth === 0 ? '分卷' : '文件夹' }}
            </span>
          </span>
          <span v-if="currentFolderId === row.id" class="text-[10px] text-accent">当前</span>
        </button>
      </div>

      <p v-if="rows.length === 0" class="mt-3 text-xs text-ink/40">
        还没有分卷或文件夹，可以在左侧目录创建。
      </p>

      <footer class="mt-4 flex justify-end border-t border-line pt-3">
        <button
          type="button"
          class="rounded border border-line px-3 py-1.5 text-xs text-ink/60 transition hover:bg-surface-muted hover:text-ink"
          @click="emit('close')"
        >
          取消
        </button>
      </footer>
    </section>
  </div>
</template>
