<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { RouterLink, useRoute } from 'vue-router'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand, toIpcError } from '@/services/ipc/invoke'
import { libraryAssetUrl } from '@/services/ipc/assets'
import { BookDetailSchema, BookFileListSchema } from '@/services/ipc/schemas'
import { getReadingProgress, saveReadingProgress } from '@/features/reader/services/readingProgress'
import {
  EpubReaderAdapter,
  type ReaderLocation,
  type ReaderLocator,
  type ReaderTocItem,
} from '@/features/reader/services/readerAdapter'
import type { BookDetail } from '@/types/app'

const route = useRoute()
const bookId = computed(() => String(route.params.id ?? ''))
const detail = ref<BookDetail | null>(null)
const toc = ref<ReaderTocItem[]>([])
const tocOpen = ref(false)
const viewer = ref<HTMLDivElement | null>(null)
const loading = ref(true)
const error = ref<string | null>(null)
const percentage = ref(0)
const currentHref = ref<string | null>(null)

const adapter = new EpubReaderAdapter()
let unsubscribe: (() => void) | null = null
let saveTimer: number | null = null
let lastLocation: ReaderLocation | null = null

const percentLabel = computed(() => `${Math.round(percentage.value * 100)}%`)
const currentHrefLabel = computed(() => currentHref.value?.split('/').pop() ?? '')

async function openReader() {
  loading.value = true
  error.value = null

  try {
    const rawDetail = await invokeCommand<unknown>(Commands.booksGet, { id: bookId.value })
    const book = BookDetailSchema.parse(rawDetail)

    const rawFiles = await invokeCommand<unknown>(Commands.booksGetFiles, {
      id: bookId.value,
    })
    const files = BookFileListSchema.parse(rawFiles)
    const file = files.find((item) => item.fileFormat.toLowerCase() === 'epub')

    if (!file) {
      throw new Error('这本书没有可读取的 EPUB 文件')
    }

    if (!viewer.value) {
      throw new Error('阅读器尚未准备好')
    }

    detail.value = book
    await adapter.open(libraryAssetUrl(file.relativePath), viewer.value)
    toc.value = adapter.getToc()
    unsubscribe = adapter.onLocationChange(handleLocation)

    const stored = await getReadingProgress(bookId.value)
    const locator = stored ? parseLocator(stored.locatorJson) : null

    if (locator) {
      try {
        await adapter.display(locator)
      } catch {
        // 旧定位失效时从当前页继续，不阻断阅读。
      }
    }
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

function parseLocator(raw: string): ReaderLocator | null {
  try {
    const value = JSON.parse(raw) as Partial<ReaderLocator>

    if (value.type === 'epub' && typeof value.cfi === 'string' && value.cfi.length > 0) {
      return {
        type: 'epub',
        cfi: value.cfi,
        href: typeof value.href === 'string' ? value.href : undefined,
      }
    }
  } catch {
    // 忽略损坏的定位数据。
  }

  return null
}

function handleLocation(location: ReaderLocation) {
  lastLocation = location
  percentage.value = location.percentage
  currentHref.value = location.locator.href ?? null

  if (saveTimer !== null) {
    window.clearTimeout(saveTimer)
  }

  saveTimer = window.setTimeout(() => {
    saveTimer = null

    if (lastLocation) {
      void persist(lastLocation)
    }
  }, 800)
}

async function persist(location: ReaderLocation) {
  const id = detail.value?.id ?? bookId.value

  if (!id) return

  try {
    await saveReadingProgress(id, JSON.stringify(location.locator), location.percentage)
  } catch {
    // 保存失败不打断阅读；下次翻页会再次尝试。
  }
}

function flushProgress() {
  if (saveTimer !== null) {
    window.clearTimeout(saveTimer)
    saveTimer = null
  }

  if (lastLocation) {
    void persist(lastLocation)
  }
}

async function goTo(item: ReaderTocItem) {
  tocOpen.value = false

  try {
    await adapter.displayHref(item.href)
  } catch {
    // 目录项失效时保持当前页。
  }
}

function nextPage() {
  void adapter.next().catch(() => {})
}

function prevPage() {
  void adapter.prev().catch(() => {})
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === 'ArrowRight') {
    void adapter.next().catch(() => {})
  } else if (event.key === 'ArrowLeft') {
    void adapter.prev().catch(() => {})
  }
}

onMounted(() => {
  void openReader()
  window.addEventListener('keydown', onKeydown)
})

onUnmounted(() => {
  window.removeEventListener('keydown', onKeydown)
  flushProgress()
  unsubscribe?.()
  adapter.destroy()
})
</script>

<template>
  <section class="flex h-full min-h-0 flex-col bg-ivory">
    <header class="flex items-center gap-3 border-b border-stone/60 px-4 py-2">
      <RouterLink
        to="/"
        class="rounded px-2 py-1 text-sm text-ink/60 transition hover:bg-mist hover:text-ink"
      >
        ← 书库
      </RouterLink>
      <span class="min-w-0 flex-1 truncate text-sm font-medium">
        {{ detail?.title ?? '阅读' }}
      </span>
      <span class="text-xs tabular-nums text-ink/50">{{ percentLabel }}</span>
      <button
        type="button"
        class="rounded px-2 py-1 text-sm text-ink/70 transition hover:bg-mist hover:text-ink disabled:opacity-40"
        :disabled="loading"
        @click="tocOpen = !tocOpen"
      >
        目录
      </button>
      <button
        type="button"
        class="rounded px-2 py-1 text-sm text-ink/70 transition hover:bg-mist hover:text-ink disabled:opacity-40"
        :disabled="loading"
        @click="prevPage"
      >
        上一页
      </button>
      <button
        type="button"
        class="rounded px-2 py-1 text-sm text-ink/70 transition hover:bg-mist hover:text-ink disabled:opacity-40"
        :disabled="loading"
        @click="nextPage"
      >
        下一页
      </button>
    </header>

    <div class="relative min-h-0 flex-1">
      <div ref="viewer" class="h-full w-full"></div>

      <div
        v-if="loading"
        class="absolute inset-0 flex items-center justify-center bg-ivory/85 text-sm text-ink/50"
      >
        正在打开…
      </div>

      <div
        v-if="error"
        class="absolute inset-0 flex flex-col items-center justify-center gap-3 bg-ivory/95 px-8 text-center"
      >
        <p class="text-sm text-red-700">{{ error }}</p>
        <RouterLink to="/" class="text-sm text-teal underline">返回书库</RouterLink>
      </div>

      <aside
        v-if="tocOpen"
        class="absolute inset-y-0 left-0 w-72 overflow-y-auto border-r border-stone/60 bg-ivory/95 p-3"
      >
        <div class="mb-2 flex items-center justify-between">
          <span class="text-xs tracking-wide text-ink/50">目录</span>
          <button
            type="button"
            class="text-xs text-ink/50 transition hover:text-ink"
            @click="tocOpen = false"
          >
            关闭
          </button>
        </div>

        <p v-if="toc.length === 0" class="px-2 py-4 text-sm text-ink/45">这本书没有目录。</p>
        <ul v-else class="space-y-1">
          <li v-for="item in toc" :key="item.id">
            <button
              type="button"
              class="w-full rounded py-1 pr-2 text-left text-sm text-ink/75 transition hover:bg-mist hover:text-ink"
              :style="{ paddingLeft: `${8 + item.level * 12}px` }"
              @click="goTo(item)"
            >
              {{ item.label }}
            </button>
          </li>
        </ul>
      </aside>
    </div>

    <footer
      class="flex items-center justify-between border-t border-stone/60 px-4 py-1 text-[11px] text-ink/40"
    >
      <span class="truncate">{{ currentHrefLabel }}</span>
      <span>← / → 翻页</span>
    </footer>
  </section>
</template>
