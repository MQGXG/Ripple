<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import { RouterLink, useRoute } from 'vue-router'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand, toIpcError } from '@/services/ipc/invoke'
import { libraryAssetUrl } from '@/services/ipc/assets'
import { BookDetailSchema, BookFileListSchema } from '@/services/ipc/schemas'
import { getReadingProgress, saveReadingProgress } from '@/features/reader/services/readingProgress'
import {
  EpubReaderAdapter,
  type ReaderContentStyle,
  type ReaderLocation,
  type ReaderLocator,
  type ReaderSelection,
  type ReaderTocItem,
} from '@/features/reader/services/readerAdapter'
import { parseReaderLocator } from '@/features/reader/services/readerUtils'
import { PdfReaderAdapter } from '@/features/reader/services/pdfReader'
import ReaderSettingsPanel from '@/features/reader/components/ReaderSettingsPanel.vue'
import { useReaderPreferences } from '@/features/reader/services/readerPreferences'
import { readerFontStack } from '@/features/reader/services/readerStyles'
import { createBookmark, deleteBookmark, listBookmarks } from '@/features/reader/services/bookmarks'
import {
  createAnnotation,
  createHighlight,
  deleteAnnotation,
  deleteHighlight,
  listHighlights,
  updateAnnotation,
  updateHighlightColor,
} from '@/features/reader/services/annotations'
import {
  splitTextChapters,
  splitTextParagraphs,
  textProgress,
  type TextChapter,
} from '@/features/reader/services/textReader'
import type { BookDetail, Bookmark, Highlight, HighlightAnnotation } from '@/types/app'
import { highlightColorNames, type HighlightColorName } from '@/theme/highlightColors'
import { readerPaletteCssVars, resolveReaderPalette } from '@/theme/readerPalettes'
import { useAppearance } from '@/theme/useAppearance'
import Button from '@/components/ui/Button.vue'
import { buttonVariants } from '@/components/ui/buttonStyles'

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
const highlights = ref<Highlight[]>([])
const highlightsOpen = ref(false)
const highlightBusy = ref(false)
const highlightError = ref<string | null>(null)
const selection = ref<ReaderSelection | null>(null)
const editingHighlightId = ref<string | null>(null)
const annotationDraft = ref('')
const readerSettingsOpen = ref(false)
const fullscreen = ref(false)
const chromeVisible = ref(true)
let chromeHideTimer: number | null = null

const { effectiveTheme } = useAppearance()
const { preferences, updatePreferences, resetPreferences } = useReaderPreferences()

const adapter = new EpubReaderAdapter()
const pdfAdapter = new PdfReaderAdapter()
let unsubscribe: (() => void) | null = null
let unsubscribeSelection: (() => void) | null = null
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
const textParagraphs = computed(() => splitTextParagraphs(currentTextChapter.value))
const readerThemeSide = computed<'light' | 'dark'>(() =>
  preferences.value.paletteMode === 'follow' ? effectiveTheme.value : preferences.value.paletteMode,
)
const readerPalette = computed(() =>
  resolveReaderPalette(preferences.value.paletteId, readerThemeSide.value),
)
const readerThemeVars = computed(() => readerPaletteCssVars(readerPalette.value))
const chromeTopInset = computed(() => (preferences.value.chromePinned ? 56 : 0))
const chromeBottomInset = computed(() => (preferences.value.chromePinned ? 44 : 0))
const panelInsetStyle = computed(() => ({
  top: chromeVisible.value ? '56px' : '0px',
  bottom: chromeVisible.value ? '44px' : '0px',
}))
const readerContentStyle = computed<ReaderContentStyle>(() => ({
  background: readerPalette.value.background,
  text: readerPalette.value.text,
  heading: readerPalette.value.heading,
  accent: readerPalette.value.accent,
  selection: readerPalette.value.selection,
  fontFamily: readerFontStack(preferences.value.fontFamily),
  fontSize: preferences.value.fontSize,
  lineHeight: preferences.value.lineHeight,
  pageWidth: preferences.value.pageWidth,
  paragraphSpacing: preferences.value.paragraphSpacing,
  textAlign: preferences.value.textAlign,
  topInset: chromeTopInset.value,
  bottomInset: chromeBottomInset.value,
}))
const readerTextStyle = computed(() => ({
  fontFamily: readerContentStyle.value.fontFamily,
  fontSize: `${readerContentStyle.value.fontSize}px`,
  lineHeight: String(readerContentStyle.value.lineHeight),
  textAlign: readerContentStyle.value.textAlign,
}))
const textViewerStyle = computed(() => ({
  paddingTop: `${chromeTopInset.value + 16}px`,
  paddingBottom: `${chromeBottomInset.value + 16}px`,
}))
const pdfViewerStyle = computed(() => ({
  paddingTop: `${chromeTopInset.value + 16}px`,
  paddingBottom: `${chromeBottomInset.value + 16}px`,
}))
const readerHighlights = computed(() =>
  highlightColorNames.map((name) => ({ name, hex: readerPalette.value.highlight[name] })),
)
const textWordCount = computed(() => currentTextChapter.value.replace(/\s/g, '').length)
const modeLabel = computed(() => {
  if (mode.value === 'pdf') return 'PDF'
  if (mode.value === 'text') return 'TXT / Markdown'
  return 'EPUB'
})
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

    try {
      highlights.value = await listHighlights(bookId.value)
      renderHighlights()
    } catch {
      highlights.value = []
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
  adapter.setReaderStyle(readerContentStyle.value)
  toc.value = adapter.getToc()
  unsubscribe = adapter.onLocationChange(handleEpubLocation)
  unsubscribeSelection = adapter.onSelected((selected) => {
    selection.value = selected
  })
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
    highlightsOpen.value = false
    readerSettingsOpen.value = false
    revealChrome()
  }
}

function toggleBookmarks() {
  bookmarksOpen.value = !bookmarksOpen.value

  if (bookmarksOpen.value) {
    tocOpen.value = false
    highlightsOpen.value = false
    readerSettingsOpen.value = false
    revealChrome()
  }
}

function toggleHighlights() {
  highlightsOpen.value = !highlightsOpen.value

  if (highlightsOpen.value) {
    tocOpen.value = false
    bookmarksOpen.value = false
    readerSettingsOpen.value = false
    revealChrome()
  }
}

function toggleReaderSettings() {
  readerSettingsOpen.value = !readerSettingsOpen.value

  if (readerSettingsOpen.value) {
    tocOpen.value = false
    bookmarksOpen.value = false
    highlightsOpen.value = false
    revealChrome()
  }
}

function clearChromeHideTimer() {
  if (chromeHideTimer !== null) {
    window.clearTimeout(chromeHideTimer)
    chromeHideTimer = null
  }
}

function hasOpenReaderPanel(): boolean {
  return readerSettingsOpen.value || tocOpen.value || bookmarksOpen.value || highlightsOpen.value
}

function hideChrome(): void {
  if (preferences.value.chromePinned || hasOpenReaderPanel()) return
  chromeVisible.value = false
}

function scheduleChromeHide(delay = 500): void {
  clearChromeHideTimer()

  if (preferences.value.chromePinned) return

  chromeHideTimer = window.setTimeout(() => {
    chromeHideTimer = null
    hideChrome()
  }, delay)
}

function revealChrome(autoHideDelay = 0): void {
  clearChromeHideTimer()
  chromeVisible.value = true

  if (autoHideDelay > 0) {
    scheduleChromeHide(autoHideDelay)
  }
}

function onChromeEnter(): void {
  clearChromeHideTimer()
  chromeVisible.value = true
}

function onChromeLeave(): void {
  scheduleChromeHide(420)
}

function toggleChromePin(): void {
  const next = !preferences.value.chromePinned
  updatePreferences({ chromePinned: next })

  if (next) {
    revealChrome()
  } else {
    scheduleChromeHide(1000)
  }
}

function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

async function syncFullscreen(): Promise<void> {
  if (!isTauriRuntime()) {
    fullscreen.value = Boolean(document.fullscreenElement)
    return
  }

  try {
    fullscreen.value = await getCurrentWindow().isFullscreen()
  } catch {
    fullscreen.value = false
  }
}

async function toggleFullscreen(): Promise<void> {
  if (isTauriRuntime()) {
    try {
      const next = !fullscreen.value
      await getCurrentWindow().setFullscreen(next)
      fullscreen.value = await getCurrentWindow().isFullscreen()
    } catch {
      fullscreen.value = false
    }
    return
  }

  try {
    if (document.fullscreenElement) {
      await document.exitFullscreen()
    } else {
      await document.documentElement.requestFullscreen()
    }
    fullscreen.value = Boolean(document.fullscreenElement)
  } catch {
    fullscreen.value = false
  }
}

function highlightFill(name: string | null): string {
  const fallback = readerPalette.value.highlight.yellow
  return readerPalette.value.highlight[name as HighlightColorName] ?? fallback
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

function highlightCfi(highlight: Highlight): string | null {
  const locator = parseReaderLocator(highlight.locatorJson)
  return locator?.type === 'epub' ? locator.cfi : null
}

function clearRenderedHighlights() {
  for (const highlight of highlights.value) {
    const cfi = highlightCfi(highlight)

    if (cfi) {
      adapter.removeHighlight(cfi)
    }
  }
}

function renderHighlights() {
  if (mode.value !== 'epub') return

  clearRenderedHighlights()

  for (const highlight of highlights.value) {
    const cfi = highlightCfi(highlight)

    if (cfi) {
      adapter.addHighlight(cfi, highlightFill(highlight.color), () =>
        openHighlightById(highlight.id),
      )
    }
  }
}

function openHighlightById(id: string) {
  const highlight = highlights.value.find((item) => item.id === id)

  if (!highlight) return

  highlightsOpen.value = true
  bookmarksOpen.value = false
  tocOpen.value = false
  editingHighlightId.value = highlight.id
  annotationDraft.value = highlight.annotations[0]?.content ?? ''
}

function cancelSelection() {
  selection.value = null
  adapter.clearSelection()
}

async function addHighlight(color: string) {
  const selected = selection.value

  if (!selected || highlightBusy.value) return

  highlightBusy.value = true
  highlightError.value = null

  try {
    const saved = await createHighlight(
      bookId.value,
      JSON.stringify({ type: 'epub', cfi: selected.cfiRange }),
      selected.text,
      color,
    )

    highlights.value = [...highlights.value, saved]
    adapter.addHighlight(selected.cfiRange, highlightFill(color), () => openHighlightById(saved.id))
    selection.value = null
    adapter.clearSelection()
  } catch (cause) {
    highlightError.value = toIpcError(cause).message
  } finally {
    highlightBusy.value = false
  }
}

async function changeHighlightColor(highlight: Highlight, color: string) {
  if (highlightBusy.value) return

  highlightBusy.value = true
  highlightError.value = null

  try {
    const saved = await updateHighlightColor(bookId.value, highlight.id, color)

    highlights.value = highlights.value.map((item) =>
      item.id === saved.id ? { ...item, color: saved.color } : item,
    )

    const cfi = highlightCfi(highlight)

    if (cfi) {
      adapter.removeHighlight(cfi)
      adapter.addHighlight(cfi, highlightFill(color), () => openHighlightById(highlight.id))
    }
  } catch (cause) {
    highlightError.value = toIpcError(cause).message
  } finally {
    highlightBusy.value = false
  }
}

async function removeHighlight(highlight: Highlight) {
  highlightError.value = null

  try {
    await deleteHighlight(bookId.value, highlight.id)

    const cfi = highlightCfi(highlight)

    if (cfi) {
      adapter.removeHighlight(cfi)
    }

    highlights.value = highlights.value.filter((item) => item.id !== highlight.id)

    if (editingHighlightId.value === highlight.id) {
      editingHighlightId.value = null
      annotationDraft.value = ''
    }
  } catch (cause) {
    highlightError.value = toIpcError(cause).message
  }
}

async function saveAnnotation(highlight: Highlight) {
  const content = annotationDraft.value.trim()

  if (!content || highlightBusy.value) return

  highlightBusy.value = true
  highlightError.value = null

  try {
    const existing = highlight.annotations[0]
    const saved = existing
      ? await updateAnnotation(bookId.value, existing.id, content)
      : await createAnnotation(bookId.value, highlight.id, content)

    highlights.value = highlights.value.map((item) =>
      item.id !== highlight.id
        ? item
        : {
            ...item,
            annotations: existing
              ? item.annotations.map((annotation) =>
                  annotation.id === saved.id ? saved : annotation,
                )
              : [...item.annotations, saved],
          },
    )
  } catch (cause) {
    highlightError.value = toIpcError(cause).message
  } finally {
    highlightBusy.value = false
  }
}

async function removeAnnotation(highlight: Highlight, annotation: HighlightAnnotation) {
  highlightError.value = null

  try {
    await deleteAnnotation(bookId.value, annotation.id)
    highlights.value = highlights.value.map((item) =>
      item.id === highlight.id
        ? {
            ...item,
            annotations: item.annotations.filter((entry) => entry.id !== annotation.id),
          }
        : item,
    )

    if (editingHighlightId.value === highlight.id) {
      annotationDraft.value = ''
    }
  } catch (cause) {
    highlightError.value = toIpcError(cause).message
  }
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

function onFullscreenChange() {
  if (!isTauriRuntime()) {
    fullscreen.value = Boolean(document.fullscreenElement)
  }
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape') {
    if (readerSettingsOpen.value) {
      readerSettingsOpen.value = false
    } else if (tocOpen.value || bookmarksOpen.value || highlightsOpen.value) {
      tocOpen.value = false
      bookmarksOpen.value = false
      highlightsOpen.value = false
    }

    if (!preferences.value.chromePinned) {
      scheduleChromeHide(200)
    }
    return
  }

  const target = event.target as HTMLElement | null

  if (target && ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName)) {
    return
  }

  if (event.key === 'ArrowRight' || event.key === 'PageDown') {
    nextPage()
  } else if (event.key === 'ArrowLeft' || event.key === 'PageUp') {
    prevPage()
  }
}

watch(
  readerContentStyle,
  (style) => {
    if (mode.value === 'epub') {
      adapter.setReaderStyle(style)
    }
  },
  { deep: true },
)

watch(readerPalette, () => {
  if (mode.value === 'epub') {
    renderHighlights()
  }
})

watch([readerSettingsOpen, tocOpen, bookmarksOpen, highlightsOpen], () => {
  if (hasOpenReaderPanel()) {
    revealChrome()
  } else if (!preferences.value.chromePinned) {
    scheduleChromeHide(500)
  }
})

watch(
  () => preferences.value.chromePinned,
  (pinned) => {
    if (pinned) {
      revealChrome()
    } else {
      scheduleChromeHide(1000)
    }
  },
)

onMounted(() => {
  void openReader()
  void syncFullscreen()
  if (!preferences.value.chromePinned) {
    scheduleChromeHide(3000)
  }
  window.addEventListener('keydown', onKeydown)
  document.addEventListener('fullscreenchange', onFullscreenChange)
})

onUnmounted(() => {
  clearChromeHideTimer()
  window.removeEventListener('keydown', onKeydown)
  document.removeEventListener('fullscreenchange', onFullscreenChange)

  if (isTauriRuntime()) {
    void getCurrentWindow()
      .setFullscreen(false)
      .catch(() => {})
  } else if (document.fullscreenElement) {
    void document.exitFullscreen().catch(() => {})
  }

  flushProgress()
  unsubscribe?.()
  unsubscribeSelection?.()
  adapter.destroy()
  pdfAdapter.destroy()
})
</script>

<template>
  <section
    class="reader-page relative flex h-full min-h-0 flex-col overflow-hidden bg-canvas text-ink"
    :style="readerThemeVars"
  >
    <div
      v-if="!preferences.chromePinned"
      class="absolute inset-x-0 top-0 z-20 h-3"
      aria-hidden="true"
      @mouseenter="revealChrome(1200)"
    ></div>

    <div
      v-if="!chromeVisible && !preferences.chromePinned"
      class="absolute left-1/2 top-0 z-40 -translate-x-1/2"
    >
      <button
        type="button"
        class="rounded-b-md border border-t-0 border-line bg-canvas/90 px-3 py-1 text-[11px] text-ink/60 shadow-sm backdrop-blur transition hover:bg-surface-muted hover:text-ink"
        @click="revealChrome()"
      >
        工具栏
      </button>
    </div>

    <header
      class="absolute inset-x-0 top-0 z-30 flex items-center gap-3 border-b border-line bg-canvas/95 px-4 py-2 shadow-sm backdrop-blur transition-all duration-300"
      :class="
        chromeVisible
          ? 'translate-y-0 opacity-100'
          : 'pointer-events-none -translate-y-full opacity-0'
      "
      @mouseenter="onChromeEnter"
      @mouseleave="onChromeLeave"
      @focusin="revealChrome()"
    >
      <RouterLink to="/library" :class="buttonVariants('ghost', 'xs')"> ← 书库 </RouterLink>
      <span class="min-w-0 flex-1 truncate text-sm font-medium">
        {{ detail?.title ?? '阅读' }}
      </span>
      <Button
        v-if="mode !== 'pdf'"
        variant="ghost"
        size="xs"
        :disabled="loading"
        @click="toggleToc"
      >
        目录
      </Button>
      <Button variant="ghost" size="xs" :disabled="loading" @click="toggleBookmarks"> 书签 </Button>
      <Button
        v-if="mode === 'epub'"
        variant="ghost"
        size="xs"
        :disabled="loading"
        @click="toggleHighlights"
      >
        高亮
      </Button>
      <Button variant="ghost" size="xs" :disabled="loading" @click="toggleReaderSettings">
        Aa
      </Button>
      <Button
        variant="ghost"
        size="xs"
        :disabled="loading"
        :aria-label="preferences.chromePinned ? '取消固定工具栏' : '固定工具栏'"
        @click="toggleChromePin"
      >
        {{ preferences.chromePinned ? '已固定' : '固定' }}
      </Button>
    </header>

    <div class="relative min-h-0 flex-1">
      <div v-if="mode === 'epub' || mode === null" ref="viewer" class="h-full w-full"></div>

      <div
        v-else-if="mode === 'pdf'"
        ref="pdfViewer"
        class="h-full overflow-auto bg-pdf px-4"
        :style="pdfViewerStyle"
      ></div>

      <div
        v-else
        ref="textViewer"
        class="h-full overflow-y-auto px-6"
        :style="textViewerStyle"
        @scroll.passive="onTextScroll"
      >
        <article class="mx-auto" :style="{ maxWidth: `${preferences.pageWidth}px` }">
          <h2 class="mb-4 text-lg font-medium" :style="{ color: 'var(--ripple-reader-heading)' }">
            {{ textChapters[textChapterIndex]?.title ?? '' }}
          </h2>
          <div :style="readerTextStyle">
            <p
              v-for="(paragraph, index) in textParagraphs"
              :key="index"
              class="whitespace-pre-wrap break-words"
              :style="{ marginBottom: `${preferences.paragraphSpacing}em` }"
            >
              {{ paragraph }}
            </p>
          </div>
        </article>
      </div>

      <ReaderSettingsPanel
        v-if="readerSettingsOpen"
        :model-value="preferences"
        :theme-side="readerThemeSide"
        :fullscreen="fullscreen"
        :style="panelInsetStyle"
        @update:model-value="updatePreferences"
        @close="readerSettingsOpen = false"
        @reset="resetPreferences"
        @toggle-fullscreen="toggleFullscreen"
      />

      <div
        v-if="selection"
        class="absolute bottom-6 left-1/2 z-10 -translate-x-1/2 rounded-lg border border-line bg-canvas/95 p-2 shadow-lg"
      >
        <div class="flex items-center gap-2">
          <span class="px-1 text-xs text-ink/50">高亮</span>
          <button
            v-for="color in readerHighlights"
            :key="color.name"
            type="button"
            class="h-6 w-6 rounded-full border border-ink/10 transition hover:scale-110 disabled:opacity-40"
            :style="{ backgroundColor: color.hex }"
            :title="color.name"
            :disabled="highlightBusy"
            @click="addHighlight(color.name)"
          ></button>
          <button
            type="button"
            class="px-2 text-xs text-ink/50 transition hover:text-ink"
            @click="cancelSelection"
          >
            取消
          </button>
        </div>
      </div>

      <div
        v-if="loading"
        class="absolute inset-0 flex items-center justify-center bg-canvas/85 text-sm text-ink/50"
      >
        正在打开…
      </div>

      <div
        v-if="error"
        class="absolute inset-0 flex flex-col items-center justify-center gap-3 bg-canvas/95 px-8 text-center"
      >
        <p class="text-sm text-danger">{{ error }}</p>
        <RouterLink to="/library" class="text-sm text-accent underline">返回书库</RouterLink>
      </div>

      <aside
        v-if="tocOpen"
        class="absolute inset-y-0 left-0 z-20 w-72 overflow-y-auto border-r border-line bg-canvas/95 p-3"
        :style="panelInsetStyle"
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
              class="w-full rounded py-1 pr-2 text-left text-sm text-ink/75 transition hover:bg-surface-muted hover:text-ink"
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
        class="absolute inset-y-0 right-0 z-20 w-80 overflow-y-auto border-l border-line bg-canvas/95 p-3"
        :style="panelInsetStyle"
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

        <Button class="w-full" :disabled="bookmarkBusy || !hasLocation" @click="addBookmark">
          {{ bookmarkBusy ? '添加中…' : '添加当前位置' }}
        </Button>

        <p v-if="bookmarkError" class="mt-2 text-xs text-danger">{{ bookmarkError }}</p>

        <p v-if="bookmarks.length === 0" class="px-2 py-6 text-center text-sm text-ink/45">
          还没有书签。
        </p>
        <ul v-else class="mt-3 space-y-1">
          <li v-for="bookmark in bookmarks" :key="bookmark.id" class="flex items-start gap-2">
            <button
              type="button"
              class="min-w-0 flex-1 rounded px-2 py-1 text-left text-sm text-ink/75 transition hover:bg-surface-muted hover:text-ink"
              @click="openBookmark(bookmark)"
            >
              <span class="block truncate">{{ bookmark.label ?? '未命名书签' }}</span>
              <span class="block text-[11px] text-ink/35">
                {{ bookmark.createdAt.slice(0, 16).replace('T', ' ') }}
              </span>
            </button>
            <button
              type="button"
              class="mt-1 shrink-0 rounded px-1 text-xs text-ink/35 transition hover:text-danger"
              @click="removeBookmark(bookmark)"
            >
              删除
            </button>
          </li>
        </ul>
      </aside>

      <aside
        v-if="highlightsOpen"
        class="absolute inset-y-0 right-0 z-20 w-96 overflow-y-auto border-l border-line bg-canvas/95 p-3"
        :style="panelInsetStyle"
      >
        <div class="mb-2 flex items-center justify-between">
          <span class="text-xs tracking-wide text-ink/50">高亮与批注</span>
          <button
            type="button"
            class="text-xs text-ink/50 transition hover:text-ink"
            @click="highlightsOpen = false"
          >
            关闭
          </button>
        </div>

        <p v-if="highlightError" class="mb-2 text-xs text-danger">{{ highlightError }}</p>

        <p v-if="highlights.length === 0" class="px-2 py-6 text-center text-sm text-ink/45">
          选中正文文字即可添加高亮。
        </p>

        <ul v-else class="space-y-3">
          <li
            v-for="highlight in highlights"
            :key="highlight.id"
            class="rounded-md border border-line p-2"
          >
            <div class="flex items-start gap-2">
              <button
                type="button"
                class="min-w-0 flex-1 text-left"
                @click="openHighlightById(highlight.id)"
              >
                <span class="block text-[11px] uppercase tracking-wide text-ink/35">
                  {{ highlight.color ?? 'yellow' }}
                </span>
                <span class="block text-sm leading-6 text-ink/75">
                  {{ highlight.selectedText }}
                </span>
              </button>
              <button
                type="button"
                class="shrink-0 rounded px-1 text-xs text-ink/35 transition hover:text-danger"
                @click="removeHighlight(highlight)"
              >
                删除
              </button>
            </div>

            <div v-if="highlight.annotations.length" class="mt-2 space-y-1">
              <p
                v-for="annotation in highlight.annotations"
                :key="annotation.id"
                class="rounded bg-surface-muted/60 px-2 py-1 text-xs text-ink/60"
              >
                {{ annotation.content }}
                <button
                  type="button"
                  class="ml-1 text-ink/30 transition hover:text-danger"
                  @click="removeAnnotation(highlight, annotation)"
                >
                  ×
                </button>
              </p>
            </div>

            <div v-if="editingHighlightId === highlight.id" class="mt-2 space-y-2">
              <textarea
                v-model="annotationDraft"
                rows="3"
                class="w-full rounded border border-line bg-surface/70 px-2 py-1 text-sm outline-none focus:border-accent"
                placeholder="写批注…"
              ></textarea>
              <div class="flex items-center justify-between">
                <div class="flex gap-1">
                  <button
                    v-for="color in readerHighlights"
                    :key="color.name"
                    type="button"
                    class="h-5 w-5 rounded-full border"
                    :class="highlight.color === color.name ? 'border-ink/50' : 'border-transparent'"
                    :style="{ backgroundColor: color.hex }"
                    :title="color.name"
                    @click="changeHighlightColor(highlight, color.name)"
                  ></button>
                </div>
                <Button
                  size="sm"
                  :disabled="highlightBusy || !annotationDraft.trim()"
                  @click="saveAnnotation(highlight)"
                >
                  保存批注
                </Button>
              </div>
            </div>
          </li>
        </ul>
      </aside>
    </div>

    <div
      v-if="!preferences.chromePinned"
      class="absolute inset-x-0 bottom-0 z-20 h-3"
      aria-hidden="true"
      @mouseenter="revealChrome(1200)"
    ></div>

    <footer
      class="absolute inset-x-0 bottom-0 z-30 flex items-center justify-between gap-4 border-t border-line bg-canvas/95 px-4 py-1.5 text-[11px] text-ink/40 shadow-sm backdrop-blur transition-all duration-300"
      :class="
        chromeVisible
          ? 'translate-y-0 opacity-100'
          : 'pointer-events-none translate-y-full opacity-0'
      "
      @mouseenter="onChromeEnter"
      @mouseleave="onChromeLeave"
      @focusin="revealChrome()"
    >
      <span class="flex min-w-0 items-center gap-2">
        <Button variant="ghost" size="xs" :disabled="loading" @click="prevPage">上一页</Button>
        <span class="min-w-0 truncate">{{ currentLabel }}</span>
      </span>
      <span class="flex shrink-0 items-center gap-3 tabular-nums">
        <span v-if="mode === 'text'">{{ textWordCount.toLocaleString() }} 字</span>
        <span>{{ percentLabel }}</span>
        <span>{{ modeLabel }}</span>
        <Button variant="ghost" size="xs" :disabled="loading" @click="nextPage">下一页</Button>
      </span>
    </footer>
  </section>
</template>

<style scoped>
.reader-page ::selection {
  background: var(--ripple-reader-selection);
  color: inherit;
}
</style>
