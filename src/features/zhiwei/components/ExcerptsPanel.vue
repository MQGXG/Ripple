<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { listExcerpts, setExcerptTags } from '@/features/reader/services/excerpts'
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

const hasFilters = computed(() => Boolean(filters.bookId || filters.tagId || filters.query.trim()))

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

watch(
  () => [filters.bookId, filters.tagId],
  () => {
    void loadExcerpts()
  },
)

watch(
  () => filters.query,
  () => {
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
    <div class="flex items-center justify-between gap-3">
      <p class="text-sm text-ink/50">把读到的细节留下来，随时回到原文。</p>
      <span class="shrink-0 text-xs text-ink/35">共 {{ excerpts.length }} 条</span>
    </div>

    <div class="space-y-2">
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
        <button
          v-if="hasFilters"
          type="button"
          class="rounded px-2 py-1 text-xs text-ink/45 transition hover:bg-surface-muted hover:text-ink"
          @click="clearFilters"
        >
          清除筛选
        </button>
      </div>

      <div v-if="tags.length > 0" class="flex flex-wrap items-center gap-1.5">
        <button
          type="button"
          class="rounded-full border px-2.5 py-0.5 text-xs transition"
          :class="
            filters.tagId === ''
              ? 'border-accent/40 bg-accent/10 text-accent'
              : 'border-line text-ink/50 hover:border-accent/30 hover:text-ink'
          "
          @click="filters.tagId = ''"
        >
          全部标签
        </button>
        <button
          v-for="tag in tags"
          :key="tag.id"
          type="button"
          class="rounded-full border px-2.5 py-0.5 text-xs transition"
          :class="
            filters.tagId === tag.id
              ? 'border-accent/40 bg-accent/10 text-accent'
              : 'border-line text-ink/50 hover:border-accent/30 hover:text-ink'
          "
          @click="filters.tagId = tag.id"
        >
          {{ tag.name }}
          <span class="ml-1 tabular-nums text-ink/35">{{ tag.count }}</span>
        </button>
      </div>
    </div>

    <p v-if="actionError" class="text-xs text-danger">{{ actionError }}</p>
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

    <ul v-else class="space-y-3">
      <li
        v-for="excerpt in excerpts"
        :key="excerpt.id"
        class="rounded-lg border border-line bg-surface/60 p-4 shadow-sm"
      >
        <div class="flex items-start justify-between gap-3">
          <div class="min-w-0">
            <p class="text-[11px] uppercase tracking-wide text-ink/35">
              {{ sourceLabel(excerpt) }}
            </p>
            <p class="mt-2 whitespace-pre-wrap text-sm leading-6 text-ink/80">
              {{ excerpt.content }}
            </p>
            <p
              v-if="excerpt.note"
              class="mt-2 rounded bg-surface-muted/60 px-3 py-2 text-xs leading-5 text-ink/55"
            >
              {{ excerpt.note }}
            </p>
          </div>
          <span class="shrink-0 text-[11px] tabular-nums text-ink/35">
            {{ formatDate(excerpt.createdAt) }}
          </span>
        </div>

        <div class="mt-3 flex flex-wrap items-center gap-1.5">
          <span
            v-for="tag in excerpt.tags"
            :key="tag.id"
            class="inline-flex items-center gap-1 rounded-full border border-line bg-surface-muted/70 px-2 py-0.5 text-[11px] text-ink/60"
          >
            {{ tag.name }}
            <button
              type="button"
              class="text-ink/35 transition hover:text-danger disabled:opacity-40"
              :aria-label="`移除标签 ${tag.name}`"
              :disabled="savingId === excerpt.id"
              @click="removeTag(excerpt, tag)"
            >
              ×
            </button>
          </span>
          <input
            :value="tagDrafts[excerpt.id] ?? ''"
            type="text"
            placeholder="加标签，回车确认"
            aria-label="给摘录添加标签"
            class="w-36 rounded-full border border-dashed border-line bg-transparent px-2 py-0.5 text-[11px] text-ink/70 outline-none focus:border-accent disabled:opacity-50"
            :disabled="savingId === excerpt.id || !excerpt.bookId"
            @input="onTagInput(excerpt, $event)"
            @keydown="onTagKeydown(excerpt, $event)"
          />
        </div>

        <div
          v-if="excerpt.citedBy.length > 0"
          class="mt-2 flex flex-wrap items-center gap-1.5 text-[11px] text-ink/40"
        >
          <span>被引用于</span>
          <button
            v-for="note in excerpt.citedBy"
            :key="note.id"
            type="button"
            class="rounded-full border border-line px-2 py-0.5 text-[11px] text-ink/55 transition hover:border-accent/30 hover:text-ink"
            @click="openCitedNote(note.title)"
          >
            {{ note.title?.trim() || '无标题笔记' }}
          </button>
        </div>

        <div class="mt-3 flex justify-end">
          <button
            type="button"
            class="rounded px-2 py-1 text-xs text-accent transition hover:bg-surface-muted disabled:cursor-not-allowed disabled:opacity-40"
            :disabled="!canOpen(excerpt)"
            @click="openExcerpt(excerpt)"
          >
            回到原文 →
          </button>
        </div>
      </li>
    </ul>
  </div>
</template>
