<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'

import ErrorBanner from '@/components/ui/ErrorBanner.vue'
import WriterSortCard from '@/features/writer/components/WriterSortCard.vue'
import { listWriterWorks, reorderWriterDesk } from '@/features/writer/services/writerWorks'
import { listWriterWorkGroups } from '@/features/writer/services/writerWorkGroups'
import { toIpcError } from '@/services/ipc/invoke'

interface SortItem {
  kind: 'work' | 'group'
  id: string
  title: string
  author: string | null
  coverPath: string | null
  hidden: boolean
  orderIndex: number
}

const router = useRouter()
const items = ref<SortItem[]>([])
const loading = ref(false)
const saving = ref(false)
const error = ref<string | null>(null)
const draggingIndex = ref<number | null>(null)
const dropIndex = ref<number | null>(null)

const hasItems = computed(() => items.value.length > 0)

onMounted(load)

async function load() {
  loading.value = true
  error.value = null

  try {
    const [works, groups] = await Promise.all([
      listWriterWorks(false, true),
      listWriterWorkGroups(true),
    ])

    const next: SortItem[] = [
      ...groups.map((group) => ({
        kind: 'group' as const,
        id: group.id,
        title: group.name,
        author: null,
        coverPath: null,
        hidden: Boolean(group.hiddenAt),
        orderIndex: group.sortOrder,
      })),
      ...works.map((work) => ({
        kind: 'work' as const,
        id: work.id,
        title: work.title,
        author: work.author,
        coverPath: work.coverPath,
        hidden: Boolean(work.hiddenAt),
        orderIndex: work.sortOrder,
      })),
    ]

    items.value = next.sort(
      (a, b) =>
        a.orderIndex - b.orderIndex ||
        (a.kind === b.kind ? 0 : a.kind === 'group' ? -1 : 1) ||
        a.title.localeCompare(b.title, 'zh-CN'),
    )
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

function onDragStart(index: number, event: DragEvent) {
  draggingIndex.value = index
  dropIndex.value = index

  if (event.dataTransfer) {
    event.dataTransfer.effectAllowed = 'move'
    event.dataTransfer.setData('text/plain', String(index))
  }
}

function onDragOver(index: number, event: DragEvent) {
  event.preventDefault()
  if (draggingIndex.value === null) return
  dropIndex.value = index
}

async function onDrop(event: DragEvent) {
  event.preventDefault()

  const from = draggingIndex.value
  const to = dropIndex.value
  draggingIndex.value = null
  dropIndex.value = null

  if (from === null || to === null || from === to) return

  const [item] = items.value.splice(from, 1)
  items.value.splice(to, 0, item)
  await persist()
}

function onDragEnd() {
  draggingIndex.value = null
  dropIndex.value = null
}

async function persist() {
  if (items.value.length === 0 || saving.value) return

  saving.value = true
  error.value = null

  try {
    await reorderWriterDesk(
      items.value.map((item) => ({ kind: item.kind, id: item.id })),
    )
  } catch (cause) {
    error.value = toIpcError(cause).message
    await load()
  } finally {
    saving.value = false
  }
}

function goBack() {
  void router.push({ name: 'writer-desk' })
}
</script>

<template>
  <section class="flex h-full flex-col bg-canvas">
    <header class="flex flex-wrap items-center gap-4 px-8 pb-4 pt-6">
      <button
        type="button"
        class="rounded px-1.5 py-1 text-sm text-ink/55 transition hover:bg-surface-muted hover:text-ink"
        @click="goBack"
      >
        ← 码字台
      </button>
      <h1 class="text-xl font-semibold text-ink">作品排序</h1>
      <span class="text-xs text-ink/40">拖拽作品或分组，松开鼠标即保存</span>
      <span v-if="saving" class="ml-auto text-xs text-accent">正在保存…</span>
    </header>

    <div class="min-h-0 flex-1 overflow-y-auto px-8 pb-10">
      <div v-if="error" class="mb-4">
        <ErrorBanner :message="error" />
      </div>

      <div v-if="loading" class="py-20 text-center text-sm text-ink/40">正在加载作品…</div>

      <div
        v-else-if="!hasItems"
        class="py-16 text-center text-sm text-ink/40"
      >
        还没有可以排序的作品或分组。
      </div>

      <div
        v-else
        class="grid grid-cols-2 gap-x-6 gap-y-8 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5"
      >
        <div
          v-for="(item, index) in items"
          :key="`${item.kind}:${item.id}`"
          draggable="true"
          class="cursor-grab rounded-md transition active:cursor-grabbing"
          :class="
            draggingIndex === index
              ? 'opacity-40'
              : dropIndex === index && draggingIndex !== null
                ? 'ring-2 ring-accent/50'
                : 'hover:-translate-y-0.5 hover:opacity-95'
          "
          @dragstart="onDragStart(index, $event)"
          @dragover="onDragOver(index, $event)"
          @drop="onDrop"
          @dragend="onDragEnd"
        >
          <WriterSortCard
            :kind="item.kind"
            :title="item.title"
            :author="item.author"
            :cover-path="item.coverPath"
            :hidden="item.hidden"
          />
        </div>
      </div>
    </div>
  </section>
</template>
