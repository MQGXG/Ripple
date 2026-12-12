<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'

import Card from '@/components/ui/Card.vue'
import EmptyState from '@/components/ui/EmptyState.vue'
import ErrorBanner from '@/components/ui/ErrorBanner.vue'
import PageHeader from '@/components/ui/PageHeader.vue'
import SearchResultIcon from '@/features/search/components/SearchResultIcon.vue'
import { searchAll } from '@/features/search/services/search'
import { toIpcError } from '@/services/ipc/invoke'
import type { SearchResult, SearchResultKind } from '@/types/app'

const router = useRouter()
const query = ref('')
const results = ref<SearchResult[]>([])
const loading = ref(false)
const error = ref<string | null>(null)
const inputRef = ref<HTMLInputElement | null>(null)
let timer: number | null = null
let requestId = 0

const groupOrder: SearchResultKind[] = [
  'document',
  'memo',
  'character',
  'book',
  'chapter',
  'excerpt',
  'note',
]

const groupLabels: Record<SearchResultKind, string> = {
  document: '写作章节',
  memo: '备忘录',
  character: '角色',
  book: '书籍',
  chapter: '书库章节',
  excerpt: '摘录',
  note: '笔记',
}

const PREVIEW_LIMIT = 6
const SEARCH_LIMIT = 20

const expandedGroups = ref<Set<SearchResultKind>>(new Set())

const groups = computed(() =>
  groupOrder
    .map((kind) => ({
      kind,
      label: groupLabels[kind],
      items: results.value.filter((item) => item.kind === kind),
    }))
    .filter((group) => group.items.length > 0),
)

function visibleItems(group: { kind: SearchResultKind; items: SearchResult[] }): SearchResult[] {
  return expandedGroups.value.has(group.kind) ? group.items : group.items.slice(0, PREVIEW_LIMIT)
}

function toggleGroup(kind: SearchResultKind) {
  const next = new Set(expandedGroups.value)

  if (next.has(kind)) next.delete(kind)
  else next.add(kind)

  expandedGroups.value = next
}

watch(query, () => {
  if (timer !== null) window.clearTimeout(timer)

  if (!query.value.trim()) {
    requestId += 1
    results.value = []
    loading.value = false
    error.value = null
    expandedGroups.value = new Set()
    return
  }

  timer = window.setTimeout(() => {
    timer = null
    void runSearch()
  }, 250)
})

onMounted(() => {
  void nextTick(() => inputRef.value?.focus())
})

onBeforeUnmount(() => {
  if (timer !== null) window.clearTimeout(timer)
})

async function runSearch() {
  const text = query.value.trim()
  if (!text) return

  const current = ++requestId
  loading.value = true
  error.value = null

  try {
    const next = await searchAll(text, SEARCH_LIMIT)
    if (current !== requestId) return
    results.value = next
    expandedGroups.value = new Set()
  } catch (cause) {
    if (current !== requestId) return
    error.value = toIpcError(cause).message
    results.value = []
  } finally {
    if (current === requestId) loading.value = false
  }
}

function openResult(result: SearchResult) {
  if (result.kind === 'document' && result.workId) {
    void router.push({
      name: 'writer-work',
      params: { workId: result.workId },
      query: result.documentId ? { document: result.documentId } : {},
    })
    return
  }

  if ((result.kind === 'book' || result.kind === 'chapter') && result.bookId) {
    void router.push({ name: 'book-detail', params: { id: result.bookId } })
    return
  }

  if (result.kind === 'memo') {
    void router.push({ name: 'writer-memos', query: { memo: result.id } })
    return
  }

  if (result.kind === 'character' && result.workId) {
    void router.push({
      name: 'writer-work',
      params: { workId: result.workId },
      query: { character: result.id },
    })
    return
  }

  if (result.kind === 'excerpt' || result.kind === 'note') {
    void router.push({ name: 'zhiwei' })
  }
}

function clearQuery() {
  query.value = ''
  void nextTick(() => inputRef.value?.focus())
}

interface SnippetPart {
  text: string
  match: boolean
}

// 与 WorkSearchPanel 相同的分片方式：只标记文本片段，不拼接 HTML，避免把内容当脚本执行。
function highlightParts(text: string): SnippetPart[] {
  const term = query.value.trim()
  if (!term) return [{ text, match: false }]

  const lowerText = text.toLowerCase()
  const lowerTerm = term.toLowerCase()
  const parts: SnippetPart[] = []
  let index = 0

  while (index < text.length) {
    const found = lowerText.indexOf(lowerTerm, index)

    if (found < 0) {
      parts.push({ text: text.slice(index), match: false })
      break
    }

    if (found > index) parts.push({ text: text.slice(index, found), match: false })
    parts.push({ text: text.slice(found, found + term.length), match: true })
    index = found + term.length
  }

  return parts.length > 0 ? parts : [{ text, match: false }]
}
</script>

<template>
  <section class="px-6 py-6 lg:px-10 lg:py-8">
    <PageHeader
      title="搜索"
      description="在书库、写作章节、备忘录、角色、摘录与笔记中查找内容。"
    />

    <Card class="mb-6">
      <label class="block">
        <span class="sr-only">搜索关键词</span>
        <span class="flex items-center gap-2.5 rounded-lg border border-line bg-canvas px-3.5 py-2.5 transition focus-within:border-accent">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" class="h-4 w-4 shrink-0 text-ink/35" aria-hidden="true">
            <circle cx="11" cy="11" r="6.5" />
            <path d="m16 16 4 4" />
          </svg>
          <input
            ref="inputRef"
            v-model="query"
            type="search"
            class="min-w-0 flex-1 bg-transparent text-sm text-ink outline-none placeholder:text-ink/30"
            placeholder="输入书名、章节、正文、摘录或笔记…"
            @keydown.esc="clearQuery"
          />
          <button
            v-if="query"
            type="button"
            class="rounded px-1.5 text-lg leading-none text-ink/35 transition hover:bg-surface-muted hover:text-ink"
            title="清空"
            @click="clearQuery"
          >
            ×
          </button>
        </span>
      </label>
    </Card>

    <ErrorBanner :message="error" />

    <p v-if="loading" class="py-10 text-center text-sm text-ink/45">搜索中…</p>

    <EmptyState
      v-else-if="!query.trim()"
      title="输入关键词开始搜索"
      description="可以搜索书名、章节标题、写作正文、备忘录、摘录与笔记。"
    />

    <EmptyState
      v-else-if="groups.length === 0"
      title="未见其澜。换个词试试。"
      description="试试更短的关键词，或换一个书名、章节名。"
    />

    <div v-else>
      <div class="mb-5 flex flex-wrap items-baseline justify-between gap-2 border-b border-line pb-3">
        <p class="text-sm text-ink/70">共 {{ results.length }} 条结果</p>
        <p class="text-xs text-ink/55">分 {{ groups.length }} 类，每类先看前 {{ PREVIEW_LIMIT }} 条</p>
      </div>

      <div class="grid gap-x-6 gap-y-7 lg:grid-cols-2 xl:grid-cols-3">
        <section v-for="group in groups" :key="group.kind" class="flex min-w-0 flex-col">
          <div class="mb-3 flex items-center gap-2.5">
            <span class="flex h-7 w-7 shrink-0 items-center justify-center rounded-md border border-line bg-surface-muted text-accent">
              <SearchResultIcon :name="group.kind" />
            </span>
            <h2 class="shrink-0 text-sm font-medium text-ink/80">{{ group.label }}</h2>
            <span class="h-px flex-1 bg-line"></span>
            <span class="shrink-0 text-[11px] tabular-nums text-ink/45">{{ group.items.length }}</span>
          </div>

          <p
            v-if="group.items.length >= SEARCH_LIMIT"
            class="-mt-1 mb-2 pl-1 text-[11px] text-ink/45"
          >
            只看前 {{ SEARCH_LIMIT }} 条，换个更具体的词
          </p>

          <Card :padded="false" class="flex flex-1 flex-col overflow-hidden">
            <div class="flex-1 divide-y divide-line">
              <button
                v-for="item in visibleItems(group)"
                :key="`${item.kind}:${item.id}`"
                type="button"
                class="group flex w-full items-start gap-3 px-4 py-3 text-left transition hover:bg-surface-muted"
                @click="openResult(item)"
              >
                <span class="min-w-0 flex-1">
                  <span class="flex items-baseline justify-between gap-2">
                    <span class="truncate text-sm font-medium text-ink">{{ item.title }}</span>
                    <span
                      v-if="item.matchCount != null"
                      class="shrink-0 text-[10px] tabular-nums text-ink/40"
                    >
                      {{ item.matchCount }} 处
                    </span>
                  </span>
                  <span
                    v-if="item.snippet"
                    class="mt-1 block line-clamp-2 text-xs leading-relaxed text-ink/55"
                  >
                    <template v-for="(part, index) in highlightParts(item.snippet)" :key="index">
                      <mark v-if="part.match" class="rounded-sm bg-accent/15 px-0.5 text-accent">{{
                        part.text
                      }}</mark>
                      <span v-else>{{ part.text }}</span>
                    </template>
                  </span>
                </span>
                <svg
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  stroke-width="1.6"
                  stroke-linecap="round"
                  stroke-linejoin="round"
                  aria-hidden="true"
                  class="mt-1 h-3.5 w-3.5 shrink-0 text-ink/25 transition group-hover:translate-x-0.5 group-hover:text-accent"
                >
                  <path d="m9 6 6 6-6 6" />
                </svg>
              </button>
            </div>

            <button
              v-if="group.items.length > PREVIEW_LIMIT"
              type="button"
              class="block w-full border-t border-line px-4 py-2.5 text-center text-xs text-ink/55 transition hover:bg-surface-muted hover:text-ink"
              :aria-expanded="expandedGroups.has(group.kind)"
              @click="toggleGroup(group.kind)"
            >
              {{ expandedGroups.has(group.kind) ? '收起' : `显示全部 ${group.items.length} 条` }}
            </button>
          </Card>
        </section>
      </div>
    </div>
  </section>
</template>
