<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref } from 'vue'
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
import { parseReaderLocator } from '@/features/reader/services/readerUtils'
import { PdfReaderAdapter } from '@/features/reader/services/pdfReader'
import { createBookmark, deleteBookmark, listBookmarks } from '@/features/reader/services/bookmarks'
import {
  splitTextChapters,
  textProgress,
  type TextChapter,
} from '@/features/reader/services/textReader'
import type { BookDetail, Bookmark } from '@/types/app'

const route = useRoute()
const bookId = computed(() => String(route.params.id ?? ''))
const detail = ref<BookDetail | null>(null)
const mode = ref<'epub' | 'text' | 'pdf' | null>(null)
const toc = ref<ReaderTocItem[]>([])
const tocOpen = ref(false)
const viewer = ref<HTMLDivElement | null>(null)
const textViewer = ref<HTMLDivElement | null>(null)
const pdfViewer = ref<HTMLDivElement | null>(null)
const textChapters = ref<TextChapter[]>([])
const textChapterIndex = ref(0)
const textPercent = ref(0)
const pdfPage = ref(1)
const pdfPageCount = ref(0)
const loading = ref(true)
const error = ref<string | null>(null)
const percentage = ref(0)
const currentHref = ref<string | null>(null)
const bookmarks = ref<Bookmark[]>([])
const bookmarksOpen = ref(false)
const bookmarkBusy = ref(false)
const bookmarkError = ref<string | null>(null)
const hasLocation = ref(false)

const adapter = new EpubReaderAdapter()
const pdfAdapter = new PdfReaderAdapter()
let unsubscribe: (() => void) | null = null
let saveTimer: number | null = null
let lastLocation: ReaderLocation | null = null

const displayPercent = computed(() =>
  mode.value === 'text' ? textPercent.value : percentage.value,
)
const percentLabel = computed(() => {
  const value = displayPercent.value * 100

  // 长书早期不足 1% 时保留一位小数，避免一直显示 0%。
  return value > 0 && value < 1 ? `${value.toFixed(1)}%` : `${Math.round(value)}%`
})
const currentTextChapter = computed(() => textChapters.value[textChapterIndex.value]?.content ?? '')
const tocItems = computed<ReaderTocItem[]>(() => {
  if (mode.value === 'pdf') return []
  if (mode.value !== 'text') return toc.value

  return textChapters.value.map((chapter, index) => ({
    id: `text-${index}`,
    label: chapter.title,
    href: '',
    level: 0,
  }))
})
const currentLabel = computed(() => {
  if (mode.value === 'pdf') {
    return pdfPageCount.value > 0 ? `第 ${pdfPage.value} / ${pdfPageCount.value} 页` : ''
  }

  if (mode.value === 'text') {
    return textChapters.value[textChapterIndex.value]?.title ?? ''
  }

  return currentHref.value?.split('/').pop() ?? ''
})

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
    const file = files.find((item) =>
      ['epub', 'pdf', 'txt', 'md'].includes(item.fileFormat.toLowerCase()),
    )

    if (!file) {
      throw new Error('这本书没有可读取的文件')
    }

    detail.value = book

    const format = file.fileFormat.toLowerCase()

    if (format === 'epub') {
      await openEpub(file.relativePath)
    } else if (format === 'pdf') {
      await openPdf(file.relativePath)
    } else {
      await openText(file.relativePath)
    }

    await restoreProgress()

    try {
      bookmarks.value = await listBookmarks(bookId.value)
    } catch {
      bookmarks.value = []
    }
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

async function openEpub(relativePath: string) {
  mode.value = 'epub'
  await nextTick()

  if (!viewer.value) {
    throw new Error('阅读器尚未准备好')
  }

  await adapter.open(libraryAssetUrl(relativePath), viewer.value)
  toc.value = adapter.getToc()
  unsubscribe = adapter.onLocationChange(handleEpubLocation)
}

async function openText(relativePath: string) {
  const response = await fetch(libraryAssetUrl(relativePath))

  if (!response.ok) {
    throw new Error('无法读取文本文件')
  }

  const text = await response.text()

  textChapters.value = splitTextChapters(text)
  textChapterIndex.value = 0
  textPercent.value = 0
  mode.value = 'text'
  await nextTick()
  updateTextProgress()
}

async function openPdf(relativePath: string) {
  mode.value = 'pdf'
  await nextTick()

  if (!pdfViewer.value) {
    throw new Error('阅读器尚未准备好')
  }

  await pdfAdapter.open(libraryAssetUrl(relativePath), pdfViewer.value)
  pdfPageCount.value = pdfAdapter.getPageCount()
  unsubscribe = pdfAdapter.onLocationChange(handlePdfLocation)

  const initial = pdfAdapter.currentLocation()

  if (initial) {
    handlePdfLocation(initial)
  }
}

async function restoreProgress() {
  const stored = await getReadingProgress(bookId.value)
  const locator = stored ? parseReaderLocator(stored.locatorJson) : null

  if (locator) {
    await applyLocator(locator)
  }
}

async function applyLocator(locator: ReaderLocator) {
  if (mode.value === 'epub' && locator.type === 'epub') {
    try {
      await adapter.display(locator)
    } catch {
      // 旧定位失效时从当前页继续，不阻断阅读。
    }
    return
  }

  if (mode.value === 'pdf' && locator.type === 'pdf') {
    await pdfAdapter.goToPage(locator.page)
    pdfPageCount.value = pdfAdapter.getPageCount()
    return
  }

  if (mode.value === 'text' && locator.type === 'text') {
    await setTextChapter(locator.chapter, locator.offset)
  }
}

function handleEpubLocation(location: ReaderLocation) {
  percentage.value = location.percentage
  currentHref.value = location.locator.type === 'epub' ? (location.locator.href ?? null) : null
  scheduleSave(location)
}

function handlePdfLocation(location: ReaderLocation) {
  pdfPage.value = location.locator.type === 'pdf' ? location.locator.page : 1
  percentage.value = location.percentage
  scheduleSave(location)
}

function scheduleSave(location: ReaderLocation) {
  lastLocation = location
  hasLocation.value = true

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

function toggleToc() {
  tocOpen.value = !tocOpen.value

  if (tocOpen.value) {
    bookmarksOpen.value = false
  }
}

function toggleBookmarks() {
  bookmarksOpen.value = !bookmarksOpen.value

  if (bookmarksOpen.value) {
    tocOpen.value = false
  }
}

function bookmarkLabel(): string {
  if (mode.value === 'text') {
    return textChapters.value[textChapterIndex.value]?.title ?? '当前阅读位置'
  }

  if (mode.value === 'pdf') {
    return pdfPageCount.value > 0 ? `第 ${pdfPage.value} / ${pdfPageCount.value} 页` : '当前页'
  }

  const href = currentHref.value

  if (!href) return '当前阅读位置'

  const target = href.split('#')[0]
  const item = toc.value.find((entry) => entry.href === href || entry.href.split('#')[0] === target)

  return item?.label ?? href.split('/').pop() ?? '当前阅读位置'
}

async function addBookmark() {
  if (bookmarkBusy.value || !lastLocation) return

  bookmarkBusy.value = true
  bookmarkError.value = null

  try {
    const saved = await createBookmark(
      bookId.value,
      JSON.stringify(lastLocation.locator),
      bookmarkLabel(),
    )
    bookmarks.value = [saved, ...bookmarks.value]
  } catch (cause) {
    bookmarkError.value = toIpcError(cause).message
  } finally {
    bookmarkBusy.value = false
  }
}

async function removeBookmark(bookmark: Bookmark) {
  bookmarkError.value = null

  try {
    await deleteBookmark(bookId.value, bookmark.id)
    bookmarks.value = bookmarks.value.filter((item) => item.id !== bookmark.id)
  } catch (cause) {
    bookmarkError.value = toIpcError(cause).message
  }
}

async function openBookmark(bookmark: Bookmark) {
  const locator = parseReaderLocator(bookmark.locatorJson)

  if (!locator) return

  bookmarksOpen.value = false
  await applyLocator(locator)
}

function updateTextProgress() {
  const element = textViewer.value

  if (!element) return

  const percent = textProgress(
    textChapterIndex.value,
    textChapters.value.length,
    element.scrollTop,
    element.scrollHeight,
    element.clientHeight,
  )

  textPercent.value = percent
  scheduleSave({
    locator: {
      type: 'text',
      chapter: textChapterIndex.value,
      offset: Math.round(element.scrollTop),
    },
    percentage: percent,
  })
}

function onTextScroll() {
  updateTextProgress()
}

async function setTextChapter(index: number, offset: number) {
  if (textChapters.value.length === 0) return

  textChapterIndex.value = Math.min(textChapters.value.length - 1, Math.max(0, index))
  await nextTick()

  if (textViewer.value) {
    textViewer.value.scrollTop =
      offset === Number.MAX_SAFE_INTEGER ? textViewer.value.scrollHeight : offset
  }

  updateTextProgress()
}

async function goTo(item: ReaderTocItem) {
  tocOpen.value = false

  if (mode.value === 'text') {
    const index = Number(item.id.replace('text-', ''))

    if (Number.isInteger(index)) {
      await setTextChapter(index, 0)
    }

    return
  }

  try {
    await adapter.displayHref(item.href)
  } catch {
    // 目录项失效时保持当前页。
  }
}

function nextPage() {
  if (mode.value === 'pdf') {
    void pdfAdapter.next().catch(() => {})
    return
  }

  if (mode.value === 'text') {
    scrollText(1)
    return
  }

  void adapter.next().catch(() => {})
}

function prevPage() {
  if (mode.value === 'pdf') {
    void pdfAdapter.prev().catch(() => {})
    return
  }

  if (mode.value === 'text') {
    scrollText(-1)
    return
  }

  void adapter.prev().catch(() => {})
}

function scrollText(direction: 1 | -1) {
  const element = textViewer.value

  if (!element) return

  const atBottom = element.scrollTop + element.clientHeight >= element.scrollHeight - 4
  const atTop = element.scrollTop <= 4

  if (direction > 0 && atBottom && textChapterIndex.value < textChapters.value.length - 1) {
    void setTextChapter(textChapterIndex.value + 1, 0)
    return
  }

  if (direction < 0 && atTop && textChapterIndex.value > 0) {
    void setTextChapter(textChapterIndex.value - 1, Number.MAX_SAFE_INTEGER)
    return
  }

  element.scrollBy({
    top: direction * element.clientHeight * 0.9,
    behavior: 'smooth',
  })
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === 'ArrowRight' || event.key === 'PageDown') {
    nextPage()
  } else if (event.key === 'ArrowLeft' || event.key === 'PageUp') {
    prevPage()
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
  pdfAdapter.destroy()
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
        v-if="mode !== 'pdf'"
        type="button"
        class="rounded px-2 py-1 text-sm text-ink/70 transition hover:bg-mist hover:text-ink disabled:opacity-40"
        :disabled="loading"
        @click="toggleToc"
      >
        目录
      </button>
      <button
        type="button"
        class="rounded px-2 py-1 text-sm text-ink/70 transition hover:bg-mist hover:text-ink disabled:opacity-40"
        :disabled="loading"
        @click="toggleBookmarks"
      >
        书签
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
      <div v-if="mode === 'epub' || mode === null" ref="viewer" class="h-full w-full"></div>

      <div
        v-else-if="mode === 'pdf'"
        ref="pdfViewer"
        class="h-full overflow-auto bg-[#d9d5cc] p-4"
      ></div>

      <div
        v-else
        ref="textViewer"
        class="h-full overflow-y-auto px-6 py-6"
        @scroll.passive="onTextScroll"
      >
        <article class="mx-auto max-w-3xl">
          <h2 class="mb-4 text-lg font-medium text-ink/80">
            {{ textChapters[textChapterIndex]?.title ?? '' }}
          </h2>
          <div class="whitespace-pre-wrap break-words text-[15px] leading-8 text-ink/85">
            {{ currentTextChapter }}
          </div>
        </article>
      </div>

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

        <p v-if="tocItems.length === 0" class="px-2 py-4 text-sm text-ink/45">这本书没有目录。</p>
        <ul v-else class="space-y-1">
          <li v-for="item in tocItems" :key="item.id">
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

      <aside
        v-if="bookmarksOpen"
        class="absolute inset-y-0 right-0 w-80 overflow-y-auto border-l border-stone/60 bg-ivory/95 p-3"
      >
        <div class="mb-2 flex items-center justify-between">
          <span class="text-xs tracking-wide text-ink/50">书签</span>
          <button
            type="button"
            class="text-xs text-ink/50 transition hover:text-ink"
            @click="bookmarksOpen = false"
          >
            关闭
          </button>
        </div>

        <button
          type="button"
          class="w-full rounded-md bg-teal px-3 py-1.5 text-sm text-ivory transition hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50"
          :disabled="bookmarkBusy || !hasLocation"
          @click="addBookmark"
        >
          {{ bookmarkBusy ? '添加中…' : '添加当前位置' }}
        </button>

        <p v-if="bookmarkError" class="mt-2 text-xs text-red-700">{{ bookmarkError }}</p>

        <p v-if="bookmarks.length === 0" class="px-2 py-6 text-center text-sm text-ink/45">
          还没有书签。
        </p>
        <ul v-else class="mt-3 space-y-1">
          <li v-for="bookmark in bookmarks" :key="bookmark.id" class="flex items-start gap-2">
            <button
              type="button"
              class="min-w-0 flex-1 rounded px-2 py-1 text-left text-sm text-ink/75 transition hover:bg-mist hover:text-ink"
              @click="openBookmark(bookmark)"
            >
              <span class="block truncate">{{ bookmark.label ?? '未命名书签' }}</span>
              <span class="block text-[11px] text-ink/35">
                {{ bookmark.createdAt.slice(0, 16).replace('T', ' ') }}
              </span>
            </button>
            <button
              type="button"
              class="mt-1 shrink-0 rounded px-1 text-xs text-ink/35 transition hover:text-red-700"
              @click="removeBookmark(bookmark)"
            >
              删除
            </button>
          </li>
        </ul>
      </aside>
    </div>

    <footer
      class="flex items-center justify-between border-t border-stone/60 px-4 py-1 text-[11px] text-ink/40"
    >
      <span class="truncate">{{ currentLabel }}</span>
      <span>← / → 翻页</span>
    </footer>
  </section>
</template>
