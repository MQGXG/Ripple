<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'

import ErrorBanner from '@/components/ui/ErrorBanner.vue'
import { useDragSort } from '@/composables/useDragSort'
import WriterSortCard from '@/features/writer/components/WriterSortCard.vue'
import WriterWorkCover from '@/features/writer/components/WriterWorkCover.vue'
import { useDeskLayout } from '@/features/writer/composables/useDeskLayout'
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
const { layout, setLayout } = useDeskLayout()
const items = ref<SortItem[]>([])
const loading = ref(false)
const saving = ref(false)
const error = ref<string | null>(null)

const hasItems = computed(() => items.value.length > 0)

function itemKey(item: SortItem): string {
  return `${item.kind}:${item.id}`
}

const dragSort = useDragSort<SortItem>({
  items,
  getId: itemKey,
  scope: 'writer-desk:works-and-groups',
  onReorder: (orderedIds) => applyOrder(orderedIds),
})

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

async function applyOrder(orderedIds: string[]) {
  const byId = new Map(items.value.map((item) => [itemKey(item), item]))
  const next = orderedIds
    .map((id) => byId.get(id))
    .filter((item): item is SortItem => item !== undefined)

  if (next.length !== items.value.length) return

  items.value = next
  await persist()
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
  <section class="flex h-full flex-col">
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
      <div class="ml-auto flex items-center gap-3">
        <span v-if="saving" class="text-xs text-accent">正在保存…</span>
        <div class="flex items-center gap-1 rounded-lg border border-line bg-canvas p-1">
          <button
            type="button"
            class="flex h-6 w-6 items-center justify-center rounded-md transition"
            :class="
              layout === 'grid'
                ? 'bg-accent text-on-accent'
                : 'text-ink/45 hover:bg-surface-muted'
            "
            title="封面网格视图"
            aria-label="网格视图"
            :aria-pressed="layout === 'grid'"
            @click="setLayout('grid')"
          >
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" class="h-3.5 w-3.5">
              <rect x="4" y="4" width="6" height="6" rx="1" />
              <rect x="14" y="4" width="6" height="6" rx="1" />
              <rect x="4" y="14" width="6" height="6" rx="1" />
              <rect x="14" y="14" width="6" height="6" rx="1" />
            </svg>
          </button>
          <button
            type="button"
            class="flex h-6 w-6 items-center justify-center rounded-md transition"
            :class="
              layout === 'list'
                ? 'bg-accent text-on-accent'
                : 'text-ink/45 hover:bg-surface-muted'
            "
            title="列表视图"
            aria-label="列表视图"
            :aria-pressed="layout === 'list'"
            @click="setLayout('list')"
          >
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" class="h-3.5 w-3.5">
              <path d="M4 6h16M4 12h16M4 18h16" />
            </svg>
          </button>
        </div>
      </div>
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

      <div v-else-if="layout === 'grid'" class="cover-grid gap-x-6 gap-y-8">
        <div
          v-for="item in items"
          :key="itemKey(item)"
          :data-drag-sort-id="itemKey(item)"
          class="cursor-grab touch-none select-none rounded-md transition active:cursor-grabbing"
          :class="
            dragSort.draggingId.value === itemKey(item)
              ? 'opacity-40'
              : dragSort.overId.value === itemKey(item) && dragSort.draggingId.value !== null
                ? 'ring-2 ring-accent/50'
                : 'hover:-translate-y-0.5 hover:opacity-95'
          "
          @pointerdown="dragSort.onPointerDown($event, item)"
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

      <div v-else class="space-y-2" data-sort-list>
        <div
          v-for="item in items"
          :key="itemKey(item)"
          :data-drag-sort-id="itemKey(item)"
          data-sort-row
          class="flex cursor-grab touch-none select-none items-center gap-3 rounded-xl border border-line bg-surface px-3 py-2.5 shadow-sm transition active:cursor-grabbing"
          :class="
            dragSort.draggingId.value === itemKey(item)
              ? 'opacity-40'
              : dragSort.overId.value === itemKey(item) && dragSort.draggingId.value !== null
                ? 'ring-2 ring-accent/50'
                : 'hover:border-accent/35 hover:bg-surface-muted/30'
          "
          @pointerdown="dragSort.onPointerDown($event, item)"
        >
          <div
            v-if="item.kind === 'work'"
            class="h-14 w-10 shrink-0 overflow-hidden rounded-[2px]"
          >
            <WriterWorkCover
              :title="item.title"
              :author="item.author"
              :cover-path="item.coverPath"
              compact
            />
          </div>
          <div
            v-else
            class="flex h-14 w-10 shrink-0 items-center justify-center rounded-md border border-line bg-surface-muted text-[11px] font-medium text-ink/45"
          >
            组
          </div>

          <div class="min-w-0 flex-1">
            <p class="truncate text-sm font-medium text-ink">{{ item.title }}</p>
            <p class="mt-0.5 truncate text-xs text-ink/45">
              {{ item.kind === 'group' ? '分组' : item.author || '未署名' }}
            </p>
          </div>

          <span
            v-if="item.hidden"
            class="shrink-0 rounded bg-surface-muted px-1.5 py-0.5 text-[10px] text-ink/50"
          >
            已隐藏
          </span>
          <span class="shrink-0 text-sm tracking-[0.2em] text-ink/25" aria-hidden="true">⋮⋮</span>
        </div>
      </div>
    </div>
  </section>
</template>
