<script setup lang="ts">
import { onBeforeUnmount, ref, watch } from 'vue'

import SidebarResizeHandle from '@/components/ui/SidebarResizeHandle.vue'
import { useResizableWidth } from '@/composables/useResizableWidth'
import { searchAll } from '@/features/search/services/search'
import WriterNavIcon from '@/features/writer/components/WriterNavIcon.vue'
import { toIpcError } from '@/services/ipc/invoke'
import type { SearchResult } from '@/types/app'

const props = defineProps<{
  open: boolean
  workId: string | null
  activeDocumentId: string | null
}>()

const emit = defineEmits<{
  close: []
  openDocument: [documentId: string, query: string]
}>()

const PANEL_MIN_WIDTH = 260
const PANEL_MAX_WIDTH = 480
const {
  width: panelWidth,
  resizing,
  onPointerDown: onResizePointerDown,
  onNudge: onResizeNudge,
} = useResizableWidth({
  storageKey: 'ripple.writer.search.width',
  defaultWidth: 320,
  min: PANEL_MIN_WIDTH,
  max: PANEL_MAX_WIDTH,
  side: 'right',
})

const query = ref('')
const results = ref<SearchResult[]>([])
const loading = ref(false)
const error = ref<string | null>(null)

let timer: ReturnType<typeof setTimeout> | null = null
let requestId = 0

watch(
  () => props.open,
  (open) => {
    if (open) {
      void run()
    } else {
      clearTimer()
    }
  },
)

watch(query, () => {
  clearTimer()
  timer = setTimeout(() => {
    timer = null
    void run()
  }, 250)
})

onBeforeUnmount(clearTimer)

function clearTimer() {
  if (timer !== null) {
    clearTimeout(timer)
    timer = null
  }
}

async function run() {
  const text = query.value.trim()

  if (!text) {
    results.value = []
    error.value = null
    loading.value = false
    return
  }

  const current = ++requestId
  loading.value = true
  error.value = null

  try {
    const next = await searchAll(text, 200, props.workId)
    if (current === requestId) results.value = next
  } catch (cause) {
    if (current === requestId) {
      error.value = toIpcError(cause).message
      results.value = []
    }
  } finally {
    if (current === requestId) loading.value = false
  }
}

interface SnippetPart {
  text: string
  match: boolean
}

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

function openResult(result: SearchResult) {
  if (result.documentId) {
    emit('openDocument', result.documentId, query.value.trim())
  }
}
</script>

<template>
  <aside
    v-if="open"
    class="chrome-scope relative flex shrink-0 flex-col overflow-hidden border-l border-line bg-surface"
    :class="{ 'select-none': resizing }"
    :style="{ width: `${panelWidth}px`, maxWidth: '100vw' }"
    role="complementary"
    aria-label="全文搜索"
  >
    <header class="flex items-center justify-between border-b border-line px-4 py-3">
      <h2 class="text-sm font-semibold text-ink">全文搜索</h2>
      <button
        type="button"
        class="flex h-7 w-7 items-center justify-center rounded text-ink/40 transition hover:bg-surface-muted hover:text-ink"
        title="关闭"
        aria-label="关闭全文搜索"
        @click="emit('close')"
      >
        <WriterNavIcon name="close" />
      </button>
    </header>

    <div class="border-b border-line px-4 py-3">
      <input
        v-model="query"
        type="search"
        class="w-full rounded border border-line bg-canvas px-2 py-1.5 text-sm text-ink outline-none focus:border-accent"
        placeholder="搜索当前作品"
      />
      <p class="mt-1.5 text-[11px] text-ink/35">仅搜索当前作品的全部章节</p>
    </div>

    <div class="min-h-0 flex-1 overflow-y-auto">
      <div v-if="loading" class="px-4 py-6 text-center text-xs text-ink/40">搜索中…</div>
      <div v-else-if="error" class="px-4 py-6 text-center text-xs text-danger">{{ error }}</div>
      <div
        v-else-if="query.trim() && results.length === 0"
        class="px-4 py-6 text-center text-xs text-ink/40"
      >
        没有找到匹配内容。
      </div>
      <div v-else-if="!query.trim()" class="px-4 py-6 text-center text-xs text-ink/35">
        输入关键词开始搜索。
      </div>

      <ul v-else class="divide-y divide-line">
        <li v-for="result in results" :key="`${result.kind}-${result.id}`">
          <button
            type="button"
            class="block w-full px-4 py-2.5 text-left transition hover:bg-surface-muted"
            :class="activeDocumentId === result.documentId ? 'bg-surface-muted' : ''"
            @click="openResult(result)"
          >
            <div class="flex items-center justify-between gap-2">
              <span class="min-w-0 flex-1 truncate text-xs font-medium text-ink">
                {{ result.title }}
              </span>
              <span class="flex shrink-0 items-center gap-1.5">
                <span v-if="result.matchCount != null" class="text-[10px] text-ink/35">
                  {{ result.matchCount }} 处
                </span>
                <span v-if="activeDocumentId === result.documentId" class="text-[10px] text-accent">
                  当前
                </span>
              </span>
            </div>
            <p class="mt-1 line-clamp-2 text-[11px] leading-relaxed text-ink/45">
              <template v-for="(part, index) in highlightParts(result.snippet)" :key="index">
                <mark v-if="part.match" class="rounded-sm bg-accent/15 px-0.5 text-accent">{{
                  part.text
                }}</mark>
                <span v-else>{{ part.text }}</span>
              </template>
            </p>
          </button>
        </li>
      </ul>
    </div>

    <footer class="border-t border-line px-4 py-2 text-[11px] text-ink/30">仅保存在本机</footer>

    <SidebarResizeHandle
      side="right"
      :width="panelWidth"
      :min="PANEL_MIN_WIDTH"
      :max="PANEL_MAX_WIDTH"
      label="调整全文搜索面板宽度"
      @start="onResizePointerDown"
      @nudge="onResizeNudge"
    />
  </aside>
</template>
