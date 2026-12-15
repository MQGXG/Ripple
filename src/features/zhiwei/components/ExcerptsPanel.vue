<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { notify } from '@/composables/useNotice'
import { useScrollBatch } from '@/composables/useScrollBatch'
import {
  addTagsMany,
  deleteExcerptsMany,
  exportExcerpts,
  listExcerpts,
  setExcerptTags,
  type ExcerptExportFormat,
  type ExcerptRef,
} from '@/features/reader/services/excerpts'
import { listTags } from '@/features/zhiwei/services/tags'
import { parseReaderLocator } from '@/features/reader/services/readerUtils'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand, toIpcError } from '@/services/ipc/invoke'
import { BookSummaryListSchema } from '@/services/ipc/schemas'
import type { BookSummary, Excerpt, Tag, TagUsage } from '@/types/app'

const router = useRouter()
const excerpts = ref<Excerpt[]>([])
const tags = ref<TagUsage[]>([])
const books = ref<BookSummary[]>([])
const loading = ref(true)
const error = ref<string | null>(null)
const actionError = ref<string | null>(null)
const savingId = ref<string | null>(null)
const tagDrafts = reactive<Record<string, string>>({})
const filters = reactive({ bookId: '', tagId: '', query: '' })
const selectedIds = ref<Set<string>>(new Set())
const batchTagDraft = ref('')
const batchBusy = ref(false)
const exportBusy = ref(false)
const exportMenuOpen = ref(false)
const detailId = ref<string | null>(null)

const sentinelRef = ref<HTMLElement | null>(null)

const { visibleCount, hasMore } = useScrollBatch({
  total: () => excerpts.value.length,
  resetKey: () => `${filters.bookId}|${filters.tagId}|${filters.query}|${detailId.value}`,
  sentinel: sentinelRef,
  batchSize: typeof IntersectionObserver === 'undefined' ? 200 : 20,
  rootMargin: '120px',
})

const visibleExcerpts = computed(() => excerpts.value.slice(0, visibleCount.value))

// 详情态只存 id，内容每次从当前列表派生，筛选或删除后不会留下过期快照。
const detailItem = computed(() => excerpts.value.find((item) => item.id === detailId.value) ?? null)

const tagEntries = computed(() => [
  { id: '', name: '全部标签', count: excerpts.value.length },
  ...tags.value.map((tag) => ({ id: tag.id, name: tag.name, count: tag.count })),
])

const hasFilters = computed(() => Boolean(filters.bookId || filters.tagId || filters.query.trim()))
const selectedExcerpts = computed(() =>
  excerpts.value.filter((excerpt) => selectedIds.value.has(excerpt.id)),
)
const allSelected = computed(
  () => excerpts.value.length > 0 && selectedExcerpts.value.length === excerpts.value.length,
)

let loadToken = 0
let searchTimer: ReturnType<typeof setTimeout> | undefined

async function loadExcerpts() {
  const token = ++loadToken
  loading.value = true
  error.value = null

  try {
    const result = await listExcerpts({
      bookId: filters.bookId || undefined,
      tagId: filters.tagId || undefined,
      query: filters.query.trim() || undefined,
      limit: 200,
    })

    if (token === loadToken) {
      excerpts.value = result
      pruneSelection()
    }
  } catch (cause) {
    if (token === loadToken) {
      error.value = toIpcError(cause).message
    }
  } finally {
    if (token === loadToken) {
      loading.value = false
    }
  }
}

async function refreshTags() {
  try {
    tags.value = await listTags('excerpt')

    if (filters.tagId && !tags.value.some((tag) => tag.id === filters.tagId)) {
      filters.tagId = ''
    }
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  }
}

async function loadBooks() {
  try {
    const raw = await invokeCommand<unknown>(Commands.booksList)
    books.value = BookSummaryListSchema.parse(raw)
  } catch {
    books.value = []
  }
}

function clearFilters() {
  filters.bookId = ''
  filters.tagId = ''
  filters.query = ''
  detailId.value = null
}

function openDetail(id: string) {
  detailId.value = id
}

function closeDetail() {
  detailId.value = null
}

function parseTags(raw: string): string[] {
  const names: string[] = []

  for (const part of raw.split(/[,，、]/)) {
    const name = part.trim()

    if (!name) continue

    if (!names.some((existing) => existing.toLowerCase() === name.toLowerCase())) {
      names.push(name)
    }
  }

  return names
}

function selectedRefs(): ExcerptRef[] {
  return selectedExcerpts.value
    .filter((excerpt): excerpt is Excerpt & { bookId: string } => Boolean(excerpt.bookId))
    .map((excerpt) => ({ bookId: excerpt.bookId, excerptId: excerpt.id }))
}

function toggleSelection(id: string) {
  const next = new Set(selectedIds.value)

  if (next.has(id)) next.delete(id)
  else next.add(id)

  selectedIds.value = next
}

function toggleSelectAll() {
  selectedIds.value = allSelected.value
    ? new Set()
    : new Set(excerpts.value.map((excerpt) => excerpt.id))
}

function clearSelection() {
  selectedIds.value = new Set()
  batchTagDraft.value = ''
}

function pruneSelection() {
  const available = new Set(excerpts.value.map((excerpt) => excerpt.id))
  selectedIds.value = new Set([...selectedIds.value].filter((id) => available.has(id)))
}

async function batchDelete() {
  if (batchBusy.value) return

  const refs = selectedRefs()

  if (refs.length === 0) return

  if (!window.confirm(`删除选中的 ${refs.length} 条摘录？`)) return

  batchBusy.value = true
  actionError.value = null

  try {
    const count = await deleteExcerptsMany(refs)
    const removed = new Set(refs.map((item) => item.excerptId))
    excerpts.value = excerpts.value.filter((excerpt) => !removed.has(excerpt.id))
    clearSelection()
    await refreshTags()
    notify.success(`已删除 ${count} 条摘录。`)
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  } finally {
    batchBusy.value = false
  }
}

async function batchAddTags() {
  if (batchBusy.value) return

  const names = parseTags(batchTagDraft.value)

  if (names.length === 0) {
    actionError.value = '请输入要添加的标签。'
    return
  }

  const refs = selectedRefs()

  if (refs.length === 0) return

  batchBusy.value = true
  actionError.value = null

  try {
    const count = await addTagsMany(refs, names)
    clearSelection()
    await loadExcerpts()
    await refreshTags()
    notify.success(`已为 ${count} 条摘录添加标签。`)
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  } finally {
    batchBusy.value = false
  }
}

async function runExport(format: ExcerptExportFormat) {
  if (exportBusy.value) return

  exportMenuOpen.value = false
  exportBusy.value = true
  actionError.value = null

  try {
    const result = await exportExcerpts(
      {
        bookId: filters.bookId || undefined,
        tagId: filters.tagId || undefined,
        query: filters.query.trim() || undefined,
      },
      format,
    )

    if (result) {
      notify.success(`已导出 ${result.count} 条摘录。`, { duration: 6000 })
    }
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  } finally {
    exportBusy.value = false
  }
}

function canOpen(excerpt: Excerpt): boolean {
  return Boolean(excerpt.bookId && excerpt.locatorJson && parseReaderLocator(excerpt.locatorJson))
}

function openExcerpt(excerpt: Excerpt) {
  if (!excerpt.bookId || !excerpt.locatorJson || !canOpen(excerpt)) return

  void router.push({
    name: 'reader',
    params: { id: excerpt.bookId },
    query: { locator: excerpt.locatorJson },
  })
}

function sourceLabel(excerpt: Excerpt): string {
  const title = excerpt.bookTitle ?? '未知书籍'
  const format = excerpt.bookFormat?.toUpperCase()
  return format ? `${title} · ${format}` : title
}

function openCitedNote(title: string | null) {
  void router.push({
    name: 'zhiwei',
    query: { tab: 'notes', q: title ?? undefined },
  })
}

function formatDate(value: string): string {
  return value.slice(0, 16).replace('T', ' ')
}

function onTagInput(excerpt: Excerpt, event: Event) {
  tagDrafts[excerpt.id] = (event.target as HTMLInputElement).value
}

async function saveTags(excerpt: Excerpt, names: string[]): Promise<boolean> {
  if (!excerpt.bookId || savingId.value) return false

  savingId.value = excerpt.id
  actionError.value = null

  try {
    const updated = await setExcerptTags(excerpt.bookId, excerpt.id, names)
    excerpts.value = excerpts.value.map((item) => (item.id === updated.id ? updated : item))
    await refreshTags()

    if (filters.tagId && !updated.tags.some((tag) => tag.id === filters.tagId)) {
      await loadExcerpts()
    }

    return true
  } catch (cause) {
    actionError.value = toIpcError(cause).message
    return false
  } finally {
    savingId.value = null
  }
}

async function addDraftTags(excerpt: Excerpt) {
  const raw = (tagDrafts[excerpt.id] ?? '').trim()

  if (!raw) return

  const names = excerpt.tags.map((tag) => tag.name)

  for (const part of raw.split(/[,，、]/)) {
    const name = part.trim()

    if (!name) continue

    if (!names.some((existing) => existing.toLowerCase() === name.toLowerCase())) {
      names.push(name)
    }
  }

  if (await saveTags(excerpt, names)) {
    tagDrafts[excerpt.id] = ''
  }
}

function onTagKeydown(excerpt: Excerpt, event: KeyboardEvent) {
  if (event.isComposing || event.keyCode === 229 || event.key !== 'Enter') return

  event.preventDefault()
  void addDraftTags(excerpt)
}

async function removeTag(excerpt: Excerpt, tag: Tag) {
  await saveTags(
    excerpt,
    excerpt.tags.filter((item) => item.id !== tag.id).map((item) => item.name),
  )
}

watch(detailItem, (item) => {
  if (!item) detailId.value = null
})

watch(
  () => [filters.bookId, filters.tagId],
  () => {
    detailId.value = null
    clearSelection()
    void loadExcerpts()
  },
)

watch(
  () => filters.query,
  () => {
    detailId.value = null
    clearSelection()
    clearTimeout(searchTimer)
    searchTimer = setTimeout(() => {
      void loadExcerpts()
    }, 250)
  },
)

onMounted(() => {
  void loadExcerpts()
  void refreshTags()
  void loadBooks()
})

onBeforeUnmount(() => {
  clearTimeout(searchTimer)
})
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center gap-2">
      <input
        v-model="filters.query"
        type="search"
        placeholder="搜索正文或备注…"
        aria-label="搜索摘录"
        class="min-w-40 flex-1 rounded-md border border-line bg-surface/70 px-3 py-1.5 text-sm outline-none focus:border-accent"
      />
      <select
        v-model="filters.bookId"
        aria-label="按书籍筛选"
        class="max-w-56 rounded-md border border-line bg-surface/70 px-2 py-1.5 text-sm text-ink/70 outline-none focus:border-accent"
      >
        <option value="">全部书籍</option>
        <option v-for="book in books" :key="book.id" :value="book.id">{{ book.title }}</option>
      </select>
      <span class="ui-numeric shrink-0 text-xs text-ink/55">
        {{ excerpts.length }} 条<span v-if="excerpts.length >= 200"> · 仅显示最近 200 条</span>
      </span>
      <button
        v-if="excerpts.length > 0"
        type="button"
        class="rounded px-2 py-1 text-xs text-ink/45 transition hover:bg-surface-muted hover:text-ink"
        @click="toggleSelectAll"
      >
        {{ allSelected ? '取消全选' : '全选' }}
      </button>
      <div class="relative">
        <button
          type="button"
          class="rounded-md border border-line px-2.5 py-1 text-xs text-ink/60 transition hover:bg-surface-muted hover:text-ink disabled:opacity-50"
          :disabled="exportBusy || excerpts.length === 0"
          @click="exportMenuOpen = !exportMenuOpen"
        >
          {{ exportBusy ? '导出中…' : '导出' }}
        </button>
        <div
          v-if="exportMenuOpen"
          class="absolute right-0 top-8 z-20 w-32 overflow-hidden rounded-md border border-line bg-canvas shadow-lg"
        >
          <button
            type="button"
            class="block w-full px-3 py-2 text-left text-xs text-ink/70 transition hover:bg-surface-muted hover:text-ink"
            @click="runExport('markdown')"
          >
            Markdown
          </button>
          <button
            type="button"
            class="block w-full px-3 py-2 text-left text-xs text-ink/70 transition hover:bg-surface-muted hover:text-ink"
            @click="runExport('json')"
          >
            JSON
          </button>
        </div>
      </div>
      <button
        v-if="hasFilters"
        type="button"
        class="rounded px-2 py-1 text-xs text-ink/45 transition hover:bg-surface-muted hover:text-ink"
        @click="clearFilters"
      >
        清除筛选
      </button>
    </div>

    <div
      v-if="selectedIds.size > 0"
      class="flex flex-wrap items-center gap-2 rounded-lg border border-accent/30 bg-accent/5 px-3 py-2"
    >
      <span class="text-xs text-ink/60">已选 {{ selectedIds.size }} 条</span>
      <input
        v-model="batchTagDraft"
        type="text"
        placeholder="批量加标签，回车确认"
        aria-label="批量添加标签"
        class="min-w-36 flex-1 rounded-md border border-line bg-surface px-2 py-1 text-xs outline-none focus:border-accent"
        :disabled="batchBusy"
        @keydown.enter.prevent="batchAddTags"
      />
      <button
        type="button"
        class="rounded-md bg-accent px-2.5 py-1 text-xs font-medium text-on-accent transition hover:opacity-90 disabled:opacity-50"
        :disabled="batchBusy"
        @click="batchAddTags"
      >
        加标签
      </button>
      <button
        type="button"
        class="rounded-md border border-danger/30 px-2.5 py-1 text-xs text-danger transition hover:bg-danger-soft disabled:opacity-50"
        :disabled="batchBusy"
        @click="batchDelete"
      >
        删除
      </button>
      <button
        type="button"
        class="rounded px-2 py-1 text-xs text-ink/45 transition hover:bg-surface-muted hover:text-ink"
        :disabled="batchBusy"
        @click="clearSelection"
      >
        取消
      </button>
    </div>

    <p v-if="actionError" class="text-xs text-danger">{{ actionError }}</p>

    <div class="grid gap-5 lg:grid-cols-[180px_minmax(0,1fr)]">
      <div
        class="flex flex-wrap content-start gap-1.5 lg:sticky lg:top-4 lg:max-h-[calc(100vh-10rem)] lg:self-start lg:flex-col lg:flex-nowrap lg:overflow-y-auto"
        role="group"
        aria-label="标签索引"
        data-zhiwei-index
      >
        <p class="mb-1 px-3 text-[11px] tracking-wide text-ink/35">标签</p>
        <button
          v-for="entry in tagEntries"
          :key="entry.id"
          type="button"
          class="ui-numeric flex items-center gap-1.5 rounded-full border px-3 py-1.5 text-xs transition lg:w-full lg:justify-between lg:rounded-md lg:border-0 lg:px-3 lg:py-2"
          :class="
            filters.tagId === entry.id
              ? 'border-accent/40 bg-accent/10 text-accent'
              : 'border-line text-ink/55 hover:border-accent/30 hover:text-ink'
          "
          :aria-pressed="filters.tagId === entry.id"
          @click="filters.tagId = entry.id"
        >
          <span class="truncate">{{ entry.name }}</span>
          <span :class="filters.tagId === entry.id ? 'text-accent/70' : 'text-ink/35'">
            {{ entry.count }}
          </span>
        </button>
      </div>

      <div class="min-w-0">
        <p v-if="loading" class="py-12 text-center text-sm text-ink/40">正在读取摘录…</p>
        <p v-else-if="error" class="py-12 text-center text-sm text-danger">{{ error }}</p>

        <div
          v-else-if="excerpts.length === 0"
          class="rounded-lg border border-dashed border-line bg-surface/40 px-6 py-16 text-center"
        >
          <p class="text-sm text-ink/55">
            {{ hasFilters ? '没有符合筛选条件的摘录。' : '还没有摘录。' }}
          </p>
          <p class="mt-2 text-xs text-ink/35">
            {{
              hasFilters
                ? '换个关键词、书籍或标签试试。'
                : '在阅读器里选中文字，点「摘录」即可保存到这里。'
            }}
          </p>
          <button
            v-if="hasFilters"
            type="button"
            class="mt-4 rounded px-2 py-1 text-xs text-accent transition hover:bg-surface-muted"
            @click="clearFilters"
          >
            清除筛选
          </button>
        </div>

        <div v-else-if="detailItem" data-zhiwei-detail>
          <button
            type="button"
            class="mb-3 rounded px-2 py-1 text-xs text-ink/50 transition hover:bg-surface-muted hover:text-ink"
            @click="closeDetail"
          >
            ← 返回列表
          </button>

          <article class="rounded-lg border border-line bg-surface/60 p-5">
            <div class="flex flex-wrap items-baseline justify-between gap-2">
              <p class="text-[11px] tracking-wide text-ink/40">
                {{ sourceLabel(detailItem) }}
              </p>
              <p class="ui-numeric text-[11px] text-ink/35">
                {{ formatDate(detailItem.createdAt) }}
              </p>
            </div>

            <p class="mt-4 whitespace-pre-wrap break-words text-sm leading-7 text-ink/85">
              {{ detailItem.content }}
            </p>

            <div
              v-if="detailItem.note"
              class="mt-4 rounded-md bg-surface-muted/60 px-3 py-2.5 text-xs leading-6 text-ink/60"
            >
              <p class="mb-1 text-[11px] text-ink/40">备注</p>
              <p class="whitespace-pre-wrap break-words">{{ detailItem.note }}</p>
            </div>

            <div class="mt-4 flex flex-wrap items-center gap-1.5">
              <span
                v-for="tag in detailItem.tags"
                :key="tag.id"
                class="inline-flex items-center gap-1 rounded-full border border-line bg-surface-muted/70 px-2 py-0.5 text-[11px] text-ink/60"
              >
                {{ tag.name }}
                <button
                  type="button"
                  class="text-ink/35 transition hover:text-danger disabled:opacity-40"
                  :aria-label="`移除标签 ${tag.name}`"
                  :disabled="savingId === detailItem.id"
                  @click="removeTag(detailItem, tag)"
                >
                  ×
                </button>
              </span>
              <input
                :value="tagDrafts[detailItem.id] ?? ''"
                type="text"
                placeholder="加标签，回车确认"
                aria-label="给摘录添加标签"
                class="w-36 rounded-full border border-dashed border-line bg-transparent px-2 py-0.5 text-[11px] text-ink/70 outline-none focus:border-accent disabled:opacity-50"
                :disabled="savingId === detailItem.id || !detailItem.bookId"
                @input="onTagInput(detailItem, $event)"
                @keydown="onTagKeydown(detailItem, $event)"
              />
            </div>

            <div
              v-if="detailItem.citedBy.length > 0"
              class="mt-4 flex flex-wrap items-center gap-1.5 text-[11px] text-ink/40"
            >
              <span>被引用于</span>
              <button
                v-for="note in detailItem.citedBy"
                :key="note.id"
                type="button"
                class="rounded-full border border-line px-2 py-0.5 text-[11px] text-ink/55 transition hover:border-accent/30 hover:text-ink"
                @click="openCitedNote(note.title)"
              >
                {{ note.title?.trim() || '无标题笔记' }}
              </button>
            </div>

            <div
              class="mt-5 flex flex-wrap items-center justify-between gap-2 border-t border-line pt-3"
            >
              <label class="flex items-center gap-2 text-xs text-ink/50">
                <input
                  type="checkbox"
                  class="h-3.5 w-3.5 accent-accent"
                  :checked="selectedIds.has(detailItem.id)"
                  :aria-label="`选择摘录 ${detailItem.content.slice(0, 12)}`"
                  @change="toggleSelection(detailItem.id)"
                />
                选中此条
              </label>
              <button
                type="button"
                class="rounded px-2 py-1 text-xs text-accent transition hover:bg-surface-muted disabled:cursor-not-allowed disabled:opacity-40"
                :disabled="!canOpen(detailItem)"
                @click="openExcerpt(detailItem)"
              >
                回到原文 →
              </button>
            </div>
          </article>
        </div>

        <template v-else>
          <ul class="space-y-2">
            <li
              v-for="excerpt in visibleExcerpts"
              :key="excerpt.id"
              data-zhiwei-item
              class="min-h-[132px] rounded-lg border bg-surface/60 p-3.5 transition [contain-intrinsic-size:auto_148px] [content-visibility:auto]"
              :class="
                selectedIds.has(excerpt.id)
                  ? 'border-accent/40'
                  : 'border-line hover:border-accent/30'
              "
            >
              <div class="flex items-start gap-3">
                <label class="mt-1 shrink-0">
                  <input
                    type="checkbox"
                    class="h-3.5 w-3.5 accent-accent"
                    :checked="selectedIds.has(excerpt.id)"
                    :aria-label="`选择摘录 ${excerpt.content.slice(0, 12)}`"
                    @change="toggleSelection(excerpt.id)"
                  />
                </label>
                <button
                  type="button"
                  class="min-w-0 flex-1 text-left"
                  @click="openDetail(excerpt.id)"
                >
                  <span class="flex items-baseline justify-between gap-3">
                    <span class="truncate text-[11px] tracking-wide text-ink/40">
                      {{ sourceLabel(excerpt) }}
                    </span>
                    <span class="ui-numeric shrink-0 text-[11px] text-ink/35">
                      {{ formatDate(excerpt.createdAt) }}
                    </span>
                  </span>
                  <span
                    class="mt-1 block line-clamp-3 max-w-[76ch] whitespace-pre-wrap break-words text-sm leading-6 text-ink/80"
                  >
                    {{ excerpt.content }}
                  </span>
                  <span class="mt-2 flex flex-wrap items-center gap-2 text-[11px] text-ink/40">
                    <span v-if="excerpt.note">有备注</span>
                    <span v-for="tag in excerpt.tags.slice(0, 3)" :key="tag.id">
                      #{{ tag.name }}
                    </span>
                    <span v-if="excerpt.citedBy.length > 0">
                      被引用于 {{ excerpt.citedBy.length }}
                    </span>
                    <span class="ml-auto shrink-0 text-accent">全文 →</span>
                  </span>
                </button>
              </div>
            </li>
          </ul>

          <div
            v-if="hasMore"
            ref="sentinelRef"
            class="py-3 text-center text-xs text-ink/55"
            aria-live="polite"
          >
            向下滚动，继续显示其余 {{ excerpts.length - visibleCount }} 条
          </div>
        </template>
      </div>
    </div>
  </div>
</template>
