<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useScrollBatch } from '@/composables/useScrollBatch'
import {
  createNote,
  deleteNote,
  listNotes,
  updateNote,
  type NoteDraft,
} from '@/features/zhiwei/services/notes'
import { listExcerpts } from '@/features/reader/services/excerpts'
import { parseReaderLocator } from '@/features/reader/services/readerUtils'
import { listTags } from '@/features/zhiwei/services/tags'
import { toIpcError } from '@/services/ipc/invoke'
import type { CitedExcerpt, Excerpt, Note, TagUsage } from '@/types/app'

const MAX_CITATIONS = 50

const route = useRoute()
const router = useRouter()
const notes = ref<Note[]>([])
const tags = ref<TagUsage[]>([])
const loading = ref(true)
const error = ref<string | null>(null)
const actionError = ref<string | null>(null)
const saving = ref(false)
const deletingId = ref<string | null>(null)
const filters = reactive({
  tagId: '',
  query: typeof route.query.q === 'string' ? route.query.q : '',
})

const draft = reactive({
  open: false,
  id: null as string | null,
  title: '',
  content: '',
  tags: '',
})
const draftCitations = ref<CitedExcerpt[]>([])
const citationPicker = reactive({
  open: false,
  query: '',
  loading: false,
  results: [] as Excerpt[],
})
const draftError = ref<string | null>(null)
const detailId = ref<string | null>(null)

const hasFilters = computed(() => Boolean(filters.tagId || filters.query.trim()))
const editing = computed(() => Boolean(draft.id))
const characterCount = computed(() => [...draft.content].length)
const citedIds = computed(() => new Set(draftCitations.value.map((item) => item.id)))

const sentinelRef = ref<HTMLElement | null>(null)

const { visibleCount, hasMore } = useScrollBatch({
  total: () => notes.value.length,
  resetKey: () => `${filters.tagId}|${filters.query}|${detailId.value}`,
  sentinel: sentinelRef,
  batchSize: typeof IntersectionObserver === 'undefined' ? 200 : 20,
  rootMargin: '120px',
})

const visibleNotes = computed(() => notes.value.slice(0, visibleCount.value))

// 详情态只存 id，内容从当前列表派生，筛选或删除后不会留过期快照。
const detailItem = computed(() => notes.value.find((item) => item.id === detailId.value) ?? null)

const tagEntries = computed(() => [
  { id: '', name: '全部标签', count: notes.value.length },
  ...tags.value.map((tag) => ({ id: tag.id, name: tag.name, count: tag.count })),
])

let loadToken = 0
let searchTimer: ReturnType<typeof setTimeout> | undefined
let citationTimer: ReturnType<typeof setTimeout> | undefined

async function loadNotes() {
  const token = ++loadToken
  loading.value = true
  error.value = null

  try {
    const result = await listNotes({
      tagId: filters.tagId || undefined,
      query: filters.query.trim() || undefined,
      limit: 200,
    })

    if (token === loadToken) {
      notes.value = result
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
    tags.value = await listTags('note')

    if (filters.tagId && !tags.value.some((tag) => tag.id === filters.tagId)) {
      filters.tagId = ''
    }
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  }
}

function clearFilters() {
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

function formatDate(value: string): string {
  return value.slice(0, 16).replace('T', ' ')
}

function noteTitle(note: Note): string {
  return note.title?.trim() || '无标题笔记'
}

function toCitedExcerpt(excerpt: Excerpt): CitedExcerpt {
  return {
    id: excerpt.id,
    bookId: excerpt.bookId,
    locatorJson: excerpt.locatorJson,
    content: excerpt.content,
    bookTitle: excerpt.bookTitle,
    bookFormat: excerpt.bookFormat,
  }
}

function citationLabel(citation: CitedExcerpt): string {
  const title = citation.bookTitle ?? '未知书籍'
  const format = citation.bookFormat?.toUpperCase()
  return format ? `${title} · ${format}` : title
}

function canOpenCitation(citation: CitedExcerpt): boolean {
  return Boolean(
    citation.bookId && citation.locatorJson && parseReaderLocator(citation.locatorJson),
  )
}

function openCitation(citation: CitedExcerpt) {
  if (!citation.bookId || !citation.locatorJson || !canOpenCitation(citation)) return

  void router.push({
    name: 'reader',
    params: { id: citation.bookId },
    query: { locator: citation.locatorJson },
  })
}

function toggleCitation(excerpt: Excerpt) {
  if (citedIds.value.has(excerpt.id)) {
    draftCitations.value = draftCitations.value.filter((item) => item.id !== excerpt.id)
    return
  }

  if (draftCitations.value.length >= MAX_CITATIONS) {
    draftError.value = `单篇笔记最多引用 ${MAX_CITATIONS} 条摘录。`
    return
  }

  draftCitations.value = [...draftCitations.value, toCitedExcerpt(excerpt)]
}

function removeCitation(id: string) {
  draftCitations.value = draftCitations.value.filter((item) => item.id !== id)
}

async function searchCitations() {
  citationPicker.loading = true

  try {
    citationPicker.results = await listExcerpts({
      query: citationPicker.query.trim() || undefined,
      limit: 20,
    })
  } catch (cause) {
    draftError.value = toIpcError(cause).message
  } finally {
    citationPicker.loading = false
  }
}

function toggleCitationPicker() {
  citationPicker.open = !citationPicker.open

  if (citationPicker.open && citationPicker.results.length === 0) {
    void searchCitations()
  }
}

function onCitationQueryInput() {
  clearTimeout(citationTimer)
  citationTimer = setTimeout(() => {
    void searchCitations()
  }, 250)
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

function openCreate() {
  draft.open = true
  draft.id = null
  draft.title = ''
  draft.content = ''
  draft.tags = ''
  draftCitations.value = []
  citationPicker.open = false
  citationPicker.query = ''
  citationPicker.results = []
  draftError.value = null
  actionError.value = null
}

function openEdit(note: Note) {
  draft.open = true
  draft.id = note.id
  draft.title = note.title ?? ''
  draft.content = note.content
  draft.tags = note.tags.map((tag) => tag.name).join(', ')
  draftCitations.value = [...note.citations]
  citationPicker.open = false
  citationPicker.query = ''
  citationPicker.results = []
  draftError.value = null
  actionError.value = null
}

function closeEditor() {
  if (saving.value) return

  draft.open = false
  draftError.value = null
}

function onEditorKeydown(event: KeyboardEvent) {
  if (event.isComposing || event.keyCode === 229) return

  if (event.key === 'Escape') {
    event.preventDefault()
    closeEditor()
    return
  }

  if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
    event.preventDefault()
    void saveDraft()
  }
}

async function saveDraft() {
  if (saving.value) return

  if (!draft.content.trim()) {
    draftError.value = '笔记内容不能为空。'
    return
  }

  saving.value = true
  draftError.value = null
  actionError.value = null

  const payload: NoteDraft = {
    title: draft.title.trim() || null,
    content: draft.content,
    tags: parseTags(draft.tags),
    citationExcerptIds: draftCitations.value.map((item) => item.id),
  }

  try {
    const saved = draft.id ? await updateNote(draft.id, payload) : await createNote(payload)

    notes.value = [saved, ...notes.value.filter((item) => item.id !== saved.id)]
    await refreshTags()

    if (filters.tagId && !saved.tags.some((tag) => tag.id === filters.tagId)) {
      await loadNotes()
    }

    draft.open = false
  } catch (cause) {
    draftError.value = toIpcError(cause).message
  } finally {
    saving.value = false
  }
}

async function removeNote(note: Note) {
  if (deletingId.value) return

  if (!window.confirm(`删除笔记「${noteTitle(note)}」？`)) return

  deletingId.value = note.id
  actionError.value = null

  try {
    await deleteNote(note.id)
    notes.value = notes.value.filter((item) => item.id !== note.id)
    await refreshTags()
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  } finally {
    deletingId.value = null
  }
}

watch(detailItem, (item) => {
  if (!item) detailId.value = null
})

watch(
  () => filters.tagId,
  () => {
    detailId.value = null
    void loadNotes()
  },
)

watch(
  () => filters.query,
  () => {
    detailId.value = null
    clearTimeout(searchTimer)
    searchTimer = setTimeout(() => {
      void loadNotes()
    }, 250)
  },
)

onMounted(() => {
  void loadNotes()
  void refreshTags()
})

onBeforeUnmount(() => {
  clearTimeout(searchTimer)
  clearTimeout(citationTimer)
})
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center gap-2">
      <input
        v-model="filters.query"
        type="search"
        placeholder="搜索标题或正文…"
        aria-label="搜索笔记"
        class="min-w-40 flex-1 rounded-md border border-line bg-surface/70 px-3 py-1.5 text-sm outline-none focus:border-accent"
      />
      <span class="ui-numeric shrink-0 text-xs text-ink/55">
        {{ notes.length }} 条<span v-if="notes.length >= 200"> · 仅显示最近 200 条</span>
      </span>
      <button
        type="button"
        class="rounded-md bg-accent px-3 py-1.5 text-xs font-medium text-on-accent transition hover:opacity-90"
        @click="openCreate"
      >
        新建笔记
      </button>
      <button
        v-if="hasFilters"
        type="button"
        class="rounded px-2 py-1 text-xs text-ink/45 transition hover:bg-surface-muted hover:text-ink"
        @click="clearFilters"
      >
        清除筛选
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

      <div class="min-w-0 space-y-4">
        <form
          v-if="draft.open"
          class="space-y-3 rounded-lg border border-accent/30 bg-surface/70 p-4"
          @submit.prevent="saveDraft"
          @keydown="onEditorKeydown"
        >
          <div class="flex items-center justify-between">
            <h2 class="text-sm font-medium text-ink/80">{{ editing ? '编辑笔记' : '新建笔记' }}</h2>
            <span class="text-[11px] text-ink/35">Ctrl / Cmd + Enter 保存，Esc 取消</span>
          </div>

          <input
            v-model="draft.title"
            type="text"
            maxlength="200"
            placeholder="标题（可选）"
            aria-label="笔记标题"
            class="w-full rounded-md border border-line bg-surface px-3 py-2 text-sm outline-none focus:border-accent"
          />
          <textarea
            v-model="draft.content"
            rows="10"
            placeholder="写点什么，支持 Markdown…"
            aria-label="笔记正文"
            class="w-full resize-y rounded-md border border-line bg-surface px-3 py-2 text-sm leading-6 outline-none focus:border-accent"
          ></textarea>
          <input
            v-model="draft.tags"
            type="text"
            placeholder="标签，用逗号分隔"
            aria-label="笔记标签"
            class="w-full rounded-md border border-line bg-surface px-3 py-2 text-sm outline-none focus:border-accent"
          />

          <div class="space-y-2 rounded-md border border-line bg-surface-muted/30 p-3">
            <div class="flex items-center justify-between gap-3">
              <span class="text-xs text-ink/55">
                引用摘录
                <span class="ml-1 tabular-nums text-ink/35">{{ draftCitations.length }}</span>
              </span>
              <button
                type="button"
                class="rounded px-2 py-1 text-xs text-accent transition hover:bg-surface-muted"
                @click="toggleCitationPicker"
              >
                {{ citationPicker.open ? '收起' : '选择摘录' }}
              </button>
            </div>

            <div v-if="draftCitations.length > 0" class="space-y-1.5">
              <div
                v-for="citation in draftCitations"
                :key="citation.id"
                class="flex items-start gap-2 rounded border border-line bg-surface/70 px-2 py-1.5"
              >
                <div class="min-w-0 flex-1">
                  <p class="text-[11px] text-ink/40">{{ citationLabel(citation) }}</p>
                  <p class="line-clamp-2 text-xs leading-5 text-ink/65">{{ citation.content }}</p>
                </div>
                <button
                  type="button"
                  class="shrink-0 rounded px-1 text-xs text-ink/35 transition hover:text-danger"
                  :aria-label="`移除引用 ${citation.content.slice(0, 12)}`"
                  @click="removeCitation(citation.id)"
                >
                  ×
                </button>
              </div>
            </div>
            <p v-else class="text-[11px] text-ink/35">还没有引用摘录。</p>

            <div v-if="citationPicker.open" class="space-y-2 border-t border-line pt-2">
              <input
                v-model="citationPicker.query"
                type="search"
                placeholder="搜索摘录内容…"
                aria-label="搜索要引用的摘录"
                class="w-full rounded-md border border-line bg-surface px-2 py-1.5 text-xs outline-none focus:border-accent"
                @input="onCitationQueryInput"
              />
              <p v-if="citationPicker.loading" class="py-3 text-center text-[11px] text-ink/40">
                正在搜索摘录…
              </p>
              <p
                v-else-if="citationPicker.results.length === 0"
                class="py-3 text-center text-[11px] text-ink/35"
              >
                没有找到摘录。
              </p>
              <ul v-else class="max-h-56 space-y-1 overflow-y-auto">
                <li v-for="excerpt in citationPicker.results" :key="excerpt.id">
                  <button
                    type="button"
                    class="w-full rounded border px-2 py-1.5 text-left transition"
                    :class="
                      citedIds.has(excerpt.id)
                        ? 'border-accent/40 bg-accent/10'
                        : 'border-transparent hover:border-line hover:bg-surface-muted/50'
                    "
                    @click="toggleCitation(excerpt)"
                  >
                    <span class="flex items-center justify-between gap-2 text-[11px] text-ink/40">
                      <span class="truncate">{{ excerpt.bookTitle ?? '未知书籍' }}</span>
                      <span class="shrink-0 text-accent">
                        {{ citedIds.has(excerpt.id) ? '已引用' : '引用' }}
                      </span>
                    </span>
                    <span class="mt-0.5 line-clamp-2 block text-xs leading-5 text-ink/70">
                      {{ excerpt.content }}
                    </span>
                  </button>
                </li>
              </ul>
            </div>
          </div>

          <p v-if="draftError" class="text-xs text-danger">{{ draftError }}</p>

          <div class="flex items-center justify-between gap-3">
            <span class="text-[11px] tabular-nums text-ink/35">{{ characterCount }} 字</span>
            <div class="flex items-center gap-2">
              <button
                type="button"
                class="rounded-md border border-line px-3 py-1.5 text-xs text-ink/60 transition hover:bg-surface-muted hover:text-ink disabled:opacity-50"
                :disabled="saving"
                @click="closeEditor"
              >
                取消
              </button>
              <button
                type="submit"
                class="rounded-md bg-accent px-3 py-1.5 text-xs font-medium text-on-accent transition hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50"
                :disabled="saving"
              >
                {{ saving ? '保存中…' : '保存' }}
              </button>
            </div>
          </div>
        </form>

        <p v-if="loading" class="py-12 text-center text-sm text-ink/40">正在读取笔记…</p>
        <p v-else-if="error" class="py-12 text-center text-sm text-danger">{{ error }}</p>

        <div
          v-else-if="notes.length === 0"
          class="rounded-lg border border-dashed border-line bg-surface/40 px-6 py-16 text-center"
        >
          <p class="text-sm text-ink/55">
            {{ hasFilters ? '没有符合筛选条件的笔记。' : '还没有笔记。' }}
          </p>
          <p class="mt-2 text-xs text-ink/35">
            {{ hasFilters ? '换个关键词或标签试试。' : '点「新建笔记」记录阅读时的想法。' }}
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
              <h2 class="text-base font-medium text-ink/85">{{ noteTitle(detailItem) }}</h2>
              <p class="ui-numeric text-[11px] text-ink/35">
                {{ formatDate(detailItem.updatedAt) }}
              </p>
            </div>

            <p class="mt-4 whitespace-pre-wrap break-words text-sm leading-7 text-ink/85">
              {{ detailItem.content }}
            </p>

            <div class="mt-4 flex flex-wrap items-center gap-1.5">
              <span
                v-for="tag in detailItem.tags"
                :key="tag.id"
                class="rounded-full border border-line bg-surface-muted/70 px-2 py-0.5 text-[11px] text-ink/60"
              >
                {{ tag.name }}
              </span>
              <span v-if="detailItem.tags.length === 0" class="text-[11px] text-ink/30">
                无标签
              </span>
            </div>

            <div v-if="detailItem.citations.length > 0" class="mt-4 space-y-1.5">
              <p class="text-[11px] text-ink/40">引用摘录 {{ detailItem.citations.length }} 条</p>
              <div
                v-for="citation in detailItem.citations"
                :key="citation.id"
                class="rounded border border-line bg-surface-muted/30 px-3 py-2"
              >
                <p class="text-[11px] text-ink/40">{{ citationLabel(citation) }}</p>
                <p class="mt-0.5 line-clamp-2 text-xs leading-5 text-ink/65">
                  {{ citation.content }}
                </p>
                <button
                  type="button"
                  class="mt-1 rounded px-1 py-0.5 text-[11px] text-accent transition hover:bg-surface-muted disabled:cursor-not-allowed disabled:opacity-40"
                  :disabled="!canOpenCitation(citation)"
                  @click="openCitation(citation)"
                >
                  回到原文 →
                </button>
              </div>
            </div>

            <div class="mt-5 flex justify-end gap-2 border-t border-line pt-3">
              <button
                type="button"
                class="rounded px-2 py-1 text-xs text-ink/50 transition hover:bg-surface-muted hover:text-ink"
                @click="openEdit(detailItem)"
              >
                编辑
              </button>
              <button
                type="button"
                class="rounded px-2 py-1 text-xs text-ink/45 transition hover:bg-danger-soft hover:text-danger disabled:cursor-not-allowed disabled:opacity-40"
                :disabled="deletingId === detailItem.id"
                @click="removeNote(detailItem)"
              >
                删除
              </button>
            </div>
          </article>
        </div>

        <template v-else>
          <ul class="space-y-2">
            <li
              v-for="note in visibleNotes"
              :key="note.id"
              data-zhiwei-item
              class="min-h-[124px] rounded-lg border border-line bg-surface/60 p-3.5 transition [contain-intrinsic-size:auto_140px] [content-visibility:auto] hover:border-accent/30"
            >
              <button type="button" class="block w-full text-left" @click="openDetail(note.id)">
                <span class="flex items-baseline justify-between gap-3">
                  <span class="truncate text-sm font-medium text-ink/85">{{
                    noteTitle(note)
                  }}</span>
                  <span class="ui-numeric shrink-0 text-[11px] text-ink/35">
                    {{ formatDate(note.updatedAt) }}
                  </span>
                </span>
                <span
                  class="mt-1 block line-clamp-3 max-w-[76ch] whitespace-pre-wrap break-words text-sm leading-6 text-ink/70"
                >
                  {{ note.content }}
                </span>
                <span class="mt-2 flex flex-wrap items-center gap-2 text-[11px] text-ink/40">
                  <span v-for="tag in note.tags.slice(0, 3)" :key="tag.id">#{{ tag.name }}</span>
                  <span v-if="note.citations.length > 0">
                    引用 {{ note.citations.length }} 条
                  </span>
                  <span class="ml-auto shrink-0 text-accent">全文 →</span>
                </span>
              </button>
            </li>
          </ul>

          <div
            v-if="hasMore"
            ref="sentinelRef"
            class="py-3 text-center text-xs text-ink/55"
            aria-live="polite"
          >
            向下滚动，继续显示其余 {{ notes.length - visibleCount }} 条
          </div>
        </template>
      </div>
    </div>
  </div>
</template>
