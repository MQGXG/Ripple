<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'

import Card from '@/components/ui/Card.vue'
import EmptyState from '@/components/ui/EmptyState.vue'
import ErrorBanner from '@/components/ui/ErrorBanner.vue'
import PageHeader from '@/components/ui/PageHeader.vue'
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
  'book',
  'chapter',
  'excerpt',
  'note',
]

const groupLabels: Record<SearchResultKind, string> = {
  document: '写作章节',
  book: '书籍',
  chapter: '书库章节',
  excerpt: '摘录',
  note: '笔记',
}

const groups = computed(() =>
  groupOrder
    .map((kind) => ({
      kind,
      label: groupLabels[kind],
      items: results.value.filter((item) => item.kind === kind),
    }))
    .filter((group) => group.items.length > 0),
)

watch(query, () => {
  if (timer !== null) window.clearTimeout(timer)

  if (!query.value.trim()) {
    requestId += 1
    results.value = []
    loading.value = false
    error.value = null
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
    const next = await searchAll(text, 20)
    if (current !== requestId) return
    results.value = next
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

  if (result.kind === 'excerpt' || result.kind === 'note') {
    void router.push({ name: 'zhiwei' })
  }
}

function clearQuery() {
  query.value = ''
  void nextTick(() => inputRef.value?.focus())
}
</script>

<template>
  <section class="px-10 py-8">
    <PageHeader
      eyebrow="SEARCH"
      title="搜索"
      description="在书库、写作章节、摘录与笔记中查找内容。"
    />

    <Card class="mb-6">
      <label class="block">
        <span class="sr-only">搜索关键词</span>
        <span class="flex items-center gap-2 rounded-lg border border-line bg-canvas px-3 py-2 transition focus-within:border-accent">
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
      <p class="mt-2 text-[11px] text-ink/35">
        支持中文子串；结果会按写作章节、书籍、书库章节、摘录与笔记分组。
      </p>
    </Card>

    <ErrorBanner :message="error" />

    <p v-if="loading" class="py-10 text-center text-sm text-ink/45">搜索中…</p>

    <EmptyState
      v-else-if="!query.trim()"
      title="输入关键词开始搜索"
      description="可以搜索书名、章节标题、写作正文、摘录与笔记。"
    />

    <EmptyState
      v-else-if="groups.length === 0"
      title="没有找到相关内容"
      description="试试更短的关键词，或换一个书名、章节名。"
    />

    <div v-else class="space-y-4">
      <section v-for="group in groups" :key="group.kind">
        <div class="mb-2 flex items-center gap-2 px-1">
          <h2 class="text-sm font-medium text-ink/75">{{ group.label }}</h2>
          <span class="text-[11px] text-ink/35">{{ group.items.length }}</span>
        </div>

        <Card class="overflow-hidden p-0">
          <button
            v-for="item in group.items"
            :key="`${item.kind}:${item.id}`"
            type="button"
            class="block w-full border-b border-line px-4 py-3 text-left transition last:border-b-0 hover:bg-surface-muted"
            @click="openResult(item)"
          >
            <p class="truncate text-sm font-medium text-ink">{{ item.title }}</p>
            <p v-if="item.snippet" class="mt-1 line-clamp-2 text-xs leading-relaxed text-ink/45">
              {{ item.snippet }}
            </p>
          </button>
        </Card>
      </section>
    </div>
  </section>
</template>
