<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'

import Card from '@/components/ui/Card.vue'
import EmptyState from '@/components/ui/EmptyState.vue'
import ErrorBanner from '@/components/ui/ErrorBanner.vue'
import PageHeader from '@/components/ui/PageHeader.vue'
import { useScrollBatch } from '@/composables/useScrollBatch'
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

// 目录按产品语汇的 5 个入口组织；7 个后端 kind 归到这些入口，不动 IPC 与数据库。
type GroupId = 'all' | 'writing' | 'memo' | 'character' | 'library' | 'collected'

interface GroupDef {
  id: Exclude<GroupId, 'all'>
  label: string
  kinds: SearchResultKind[]
}

const groupDefs: GroupDef[] = [
  { id: 'writing', label: '写作章节', kinds: ['document'] },
  { id: 'memo', label: '备忘录', kinds: ['memo'] },
  { id: 'character', label: '角色', kinds: ['character'] },
  { id: 'library', label: '书库', kinds: ['book', 'chapter'] },
  { id: 'collected', label: '摘录与笔记', kinds: ['excerpt', 'note'] },
]

// 空态检索台：把「能搜到什么」写出来，点一行即预选该入口并回到输入框。
const scopeHints: Array<{ id: Exclude<GroupId, 'all'>; label: string; hint: string }> = [
  { id: 'library', label: '书库', hint: '书名、作者与章节标题' },
  { id: 'writing', label: '写作章节', hint: '章节标题与写作正文' },
  { id: 'memo', label: '备忘录', hint: '备忘录标题与内容' },
  { id: 'character', label: '角色', hint: '角色名、别名与简介' },
  { id: 'collected', label: '摘录与笔记', hint: '摘录正文、备注与笔记正文' },
]

// 与 Rust 侧 MAX_LIMIT 对齐：每类最多取这么多条，不放大单次查询成本。
const SEARCH_LIMIT = 50
const BATCH_SIZE = 30

const activeGroup = ref<GroupId>('all')
const pendingGroup = ref<GroupId>('all')
const activeIndex = ref(-1)
const batchSentinel = ref<HTMLElement | null>(null)

const rankOf = (kind: SearchResultKind) => groupOrder.indexOf(kind)

// 后端按实体顺序返回，这里按分类优先级做一次稳定排序，保证同一入口的条目连续。
const orderedResults = computed(() =>
  [...results.value].sort((a, b) => rankOf(a.kind) - rankOf(b.kind)),
)

const counts = computed(() => {
  const map = new Map<SearchResultKind, number>()
  for (const item of results.value) {
    map.set(item.kind, (map.get(item.kind) ?? 0) + 1)
  }
  return map
})

const groupCounts = computed(() => {
  const map = new Map<string, number>()
  for (const def of groupDefs) {
    map.set(def.id, results.value.filter((item) => def.kinds.includes(item.kind)).length)
  }
  return map
})

const hasResults = computed(() => results.value.length > 0)

// 空态与结果态共用同一套目录 DOM：位置不跳变，只是空态不带计数、点击变预选。
const navEntries = computed(() => {
  if (!hasResults.value) {
    return [
      { id: 'all' as const, label: '全部', count: 0 },
      ...groupDefs.map((def) => ({ id: def.id, label: def.label, count: 0 })),
    ]
  }

  return [
    { id: 'all' as const, label: '全部', count: results.value.length },
    ...groupDefs
      .filter((def) => (groupCounts.value.get(def.id) ?? 0) > 0)
      .map((def) => ({ id: def.id, label: def.label, count: groupCounts.value.get(def.id) ?? 0 })),
  ]
})

const truncated = computed(() => [...counts.value.values()].some((count) => count >= SEARCH_LIMIT))

const filtered = computed(() => {
  const list = orderedResults.value
  if (activeGroup.value === 'all') return list
  const def = groupDefs.find((item) => item.id === activeGroup.value)
  return def ? list.filter((item) => def.kinds.includes(item.kind)) : list
})

const { shownCount, hasMore, loadMore } = useScrollBatch({
  total: () => filtered.value.length,
  resetKey: () => `${query.value}|${activeGroup.value}|${results.value.length}`,
  sentinel: batchSentinel,
  batchSize: BATCH_SIZE,
})

const visibleItems = computed(() => filtered.value.slice(0, shownCount.value))

interface ResultSection {
  id: string
  label: string
  count: number
  startIndex: number
  items: SearchResult[]
}

// 分段只切 visibleItems：段头显示该入口的总条数，条目仍受分批渲染约束，DOM 恒定。
const sections = computed<ResultSection[]>(() => {
  const list = filtered.value
  const shown = visibleItems.value
  const out: ResultSection[] = []
  let offset = 0

  for (const def of groupDefs) {
    const count = list.filter((item) => def.kinds.includes(item.kind)).length
    if (count === 0) continue

    out.push({
      id: def.id,
      label: def.label,
      count,
      startIndex: offset,
      items: shown.slice(offset, offset + count),
    })
    offset += count
  }

  return out
})

watch(query, () => {
  if (timer !== null) window.clearTimeout(timer)
  activeIndex.value = -1

  if (!query.value.trim()) {
    requestId += 1
    results.value = []
    loading.value = false
    error.value = null
    activeGroup.value = 'all'
    pendingGroup.value = 'all'
    return
  }

  // 1–2 字会走后端 LIKE 全表扫描，稍长的防抖能减少无效请求。
  const delay = Array.from(query.value.trim()).length < 3 ? 400 : 250

  timer = window.setTimeout(() => {
    timer = null
    void runSearch()
  }, delay)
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
    activeGroup.value = pendingGroup.value
    activeIndex.value = -1
  } catch (cause) {
    if (current !== requestId) return
    error.value = toIpcError(cause).message
    results.value = []
  } finally {
    if (current === requestId) loading.value = false
  }
}

function selectGroup(id: GroupId) {
  activeGroup.value = id
  activeIndex.value = -1
  if (!hasResults.value) pendingGroup.value = id
}

function chooseScope(id: Exclude<GroupId, 'all'>) {
  selectGroup(id)
  void nextTick(() => inputRef.value?.focus())
}

function moveActive(step: number) {
  if (filtered.value.length === 0) return

  const next = Math.min(Math.max(activeIndex.value + step, 0), filtered.value.length - 1)
  activeIndex.value = next

  if (next >= shownCount.value) loadMore()

  void nextTick(() => {
    const element = document.querySelector<HTMLElement>('[data-search-active="true"]')
    element?.scrollIntoView?.({ block: 'nearest' })
  })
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

function openActive() {
  const target = filtered.value[activeIndex.value]
  if (target) openResult(target)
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
    <PageHeader title="搜索" description="在书库、写作章节、备忘录、角色、摘录与笔记中查找内容。" />

    <div class="mb-5">
      <label class="block">
        <span class="sr-only">搜索关键词</span>
        <span
          class="flex items-center gap-3 rounded-lg border border-line bg-canvas px-4 py-3 transition focus-within:border-accent focus-within:shadow-[var(--shadow-focus)]"
        >
          <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.6"
            class="h-4 w-4 shrink-0 text-ink/35"
            aria-hidden="true"
          >
            <circle cx="11" cy="11" r="6.5" />
            <path d="m16 16 4 4" />
          </svg>
          <input
            ref="inputRef"
            v-model="query"
            type="search"
            class="min-w-0 flex-1 bg-transparent text-base text-ink placeholder:text-ink/30"
            placeholder="输入书名、作者、章节、正文、备忘录、角色、摘录或笔记…"
            aria-controls="search-results"
            @keydown.esc="clearQuery"
            @keydown.down.prevent="moveActive(1)"
            @keydown.up.prevent="moveActive(-1)"
            @keydown.enter.prevent="openActive"
          />
          <button
            v-if="query"
            type="button"
            class="rounded px-1.5 text-lg leading-none text-ink/35 transition hover:bg-surface-muted hover:text-ink"
            title="清空"
            aria-label="清空"
            @click="clearQuery"
          >
            ×
          </button>
        </span>
      </label>
      <p class="mt-2 px-1 text-[11px] text-ink/40">↑ ↓ 选择结果，Enter 打开，Esc 清空</p>
    </div>

    <ErrorBanner :message="error" />

    <div class="grid gap-5 lg:grid-cols-[180px_minmax(0,1fr)]">
      <div
        class="flex flex-wrap content-start gap-1.5 lg:sticky lg:top-4 lg:self-start lg:flex-col lg:flex-nowrap"
        role="group"
        aria-label="检索范围"
        data-search-groups
      >
        <p v-if="!hasResults" class="mb-1 px-3 text-[11px] tracking-wide text-ink/35">检索范围</p>
        <button
          v-for="entry in navEntries"
          :key="entry.id"
          type="button"
          class="ui-numeric flex items-center gap-1.5 rounded-full border px-3 py-1.5 text-xs transition lg:w-full lg:justify-between lg:rounded-md lg:border-0 lg:px-3 lg:py-2"
          :class="
            activeGroup === entry.id
              ? 'border-accent/40 bg-accent/10 text-accent'
              : 'border-line text-ink/55 hover:border-accent/30 hover:text-ink'
          "
          :aria-pressed="activeGroup === entry.id"
          @click="selectGroup(entry.id)"
        >
          {{ entry.label }}
          <span
            v-if="entry.count > 0"
            :class="activeGroup === entry.id ? 'text-accent/70' : 'text-ink/35'"
          >
            {{ entry.count }}
          </span>
        </button>
      </div>

      <div id="search-results" class="min-w-0">
        <p v-if="loading" class="py-10 text-center text-sm text-ink/45">搜索中…</p>

        <div v-else-if="!query.trim()" data-search-welcome>
          <h2 class="text-base font-medium text-ink/75">输入关键词开始搜索</h2>
          <p class="mt-1.5 max-w-2xl text-sm leading-relaxed text-ink/50">
            可以搜索书名与作者、章节标题、写作正文、备忘录、角色、摘录与笔记。
          </p>

          <div class="mt-5 grid gap-2 sm:grid-cols-2">
            <button
              v-for="scope in scopeHints"
              :key="scope.id"
              type="button"
              data-search-scope
              class="group flex items-start gap-3 rounded-lg border border-line bg-surface/40 px-4 py-3 text-left transition hover:border-accent/30 hover:bg-surface-muted"
              :class="activeGroup === scope.id ? 'border-accent/40 bg-accent/5' : ''"
              :aria-pressed="activeGroup === scope.id"
              @click="chooseScope(scope.id)"
            >
              <span class="mt-1 h-1.5 w-1.5 shrink-0 rounded-full bg-accent/50"></span>
              <span class="min-w-0">
                <span class="block text-sm text-ink/80">{{ scope.label }}</span>
                <span class="mt-0.5 block text-xs leading-relaxed text-ink/45">
                  {{ scope.hint }}
                </span>
              </span>
            </button>
          </div>

          <p class="mt-5 max-w-2xl text-xs leading-relaxed text-ink/40">
            点一个范围可以只在该范围内查找。短词也能搜，只是翻遍全书会稍慢一些。
          </p>
        </div>

        <EmptyState
          v-else-if="results.length === 0"
          title="未见其澜。换个词试试。"
          description="试试更短的关键词，或换一个书名、章节名。"
        />

        <template v-else>
          <div class="mb-3 flex flex-wrap items-baseline justify-between gap-2">
            <p class="text-sm text-ink/70">
              共 <span class="ui-numeric font-medium text-ink">{{ results.length }}</span> 条结果 ·
              {{ navEntries.length - 1 }} 类
            </p>
            <p v-if="truncated" class="text-xs text-ink/45">
              每类先看 {{ SEARCH_LIMIT }} 条，换个更具体的词能看到更多
            </p>
          </div>

          <Card :padded="false" class="overflow-hidden">
            <div v-for="section in sections" :key="section.id">
              <div
                class="flex items-baseline justify-between border-b border-line bg-surface-muted px-5 py-2"
                data-search-section
              >
                <span class="text-xs font-medium text-ink/70">{{ section.label }}</span>
                <span class="ui-numeric text-[11px] text-ink/40">{{ section.count }} 条</span>
              </div>

              <div class="divide-y divide-line">
                <button
                  v-for="(item, localIndex) in section.items"
                  :key="`${item.kind}:${item.id}`"
                  type="button"
                  class="group flex w-full items-start gap-3.5 px-5 py-3.5 text-left transition [contain-intrinsic-size:auto_88px] [content-visibility:auto]"
                  :class="
                    activeIndex === section.startIndex + localIndex
                      ? 'bg-accent/10'
                      : 'hover:bg-surface-muted'
                  "
                  :data-search-active="
                    activeIndex === section.startIndex + localIndex ? 'true' : 'false'
                  "
                  @click="openResult(item)"
                  @mouseenter="activeIndex = section.startIndex + localIndex"
                >
                  <span
                    class="mt-0.5 flex h-8 w-8 shrink-0 items-center justify-center rounded-md border border-line bg-surface-muted text-accent"
                  >
                    <SearchResultIcon :name="item.kind" />
                  </span>

                  <span class="min-w-0 flex-1">
                    <span class="flex items-baseline justify-between gap-3">
                      <span class="truncate text-sm font-medium text-ink">{{ item.title }}</span>
                      <span class="flex shrink-0 items-center gap-2">
                        <span
                          v-if="item.matchCount != null"
                          class="ui-numeric text-[11px] text-ink/40"
                        >
                          {{ item.matchCount }} 处
                        </span>
                        <span class="text-[11px] text-ink/40">{{ groupLabels[item.kind] }}</span>
                      </span>
                    </span>
                    <span
                      v-if="item.snippet"
                      class="mt-1 block max-w-[72ch] line-clamp-2 text-xs leading-relaxed text-ink/65"
                    >
                      <template
                        v-for="(part, partIndex) in highlightParts(item.snippet)"
                        :key="partIndex"
                      >
                        <mark
                          v-if="part.match"
                          class="rounded-sm bg-accent/15 px-0.5 text-accent"
                          >{{ part.text }}</mark
                        >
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
                    class="mt-2 h-3.5 w-3.5 shrink-0 text-ink/25 transition group-hover:translate-x-0.5 group-hover:text-accent"
                  >
                    <path d="m9 6 6 6-6 6" />
                  </svg>
                </button>
              </div>
            </div>

            <div v-if="hasMore" ref="batchSentinel" class="border-t border-line">
              <button
                type="button"
                class="block w-full px-5 py-3 text-center text-xs text-ink/55 transition hover:bg-surface-muted hover:text-ink"
                @click="loadMore"
              >
                继续显示（还有 {{ filtered.length - shownCount }} 条）
              </button>
            </div>
          </Card>
        </template>
      </div>
    </div>
  </section>
</template>
