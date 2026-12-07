<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, reactive, ref, watch } from 'vue'
import { RouterLink, useRoute } from 'vue-router'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand, toIpcError } from '@/services/ipc/invoke'
import { getSetting, setSetting, SettingsKeys } from '@/services/settings'
import { libraryAssetUrl } from '@/services/ipc/assets'
import { BookDetailSchema, BookFileListSchema } from '@/services/ipc/schemas'
import { getReadingProgress, saveReadingProgress } from '@/features/reader/services/readingProgress'
import {
  createExcerpt,
  deleteExcerpt,
  listExcerpts,
  updateExcerptNote,
} from '@/features/reader/services/excerpts'
import {
  EpubReaderAdapter,
  type ReaderContentStyle,
  type ReaderLocation,
  type ReaderLocator,
  type ReaderParagraph,
  type ReaderSearchMatch,
  type ReaderSelection,
  type ReaderTocItem,
} from '@/features/reader/services/readerAdapter'
import { findActivePdfTocId, parseReaderLocator } from '@/features/reader/services/readerUtils'
import { PdfReaderAdapter } from '@/features/reader/services/pdfReader'
import type { PdfHighlightOverlay, PdfMetadata } from '@/features/reader/services/pdfReader'
import { textOffsetAtPoint } from '@/features/reader/services/pdfText'
import ReaderSettingsPanel from '@/features/reader/components/ReaderSettingsPanel.vue'
import ReaderSidebar from '@/features/reader/components/ReaderSidebar.vue'
import ReaderSelectionToolbar from '@/features/reader/components/ReaderSelectionToolbar.vue'
import ReaderAutoScrollBar from '@/features/reader/components/ReaderAutoScrollBar.vue'
import ReaderParagraphBar from '@/features/reader/components/ReaderParagraphBar.vue'
import ReaderRsvpOverlay from '@/features/reader/components/ReaderRsvpOverlay.vue'
import {
  normalizeRsvpWpm,
  rsvpWordDuration,
  splitRsvpWords,
  type RsvpWord,
} from '@/features/reader/services/rsvp'
import ReaderChapterRulesPanel from '@/features/reader/components/ReaderChapterRulesPanel.vue'
import ReaderPdfInfoPanel from '@/features/reader/components/ReaderPdfInfoPanel.vue'
import ReaderTermHighlightPanel from '@/features/reader/components/ReaderTermHighlightPanel.vue'
import TermHighlightEditDialog from '@/features/reader/components/TermHighlightEditDialog.vue'
import ReaderNoteComposer from '@/features/reader/components/ReaderNoteComposer.vue'
import ReaderMoreMenu from '@/features/reader/components/ReaderMoreMenu.vue'
import type { ReaderMoreMenuItem } from '@/features/reader/components/readerMoreMenuTypes'
import ReaderSearchPanel from '@/features/reader/components/ReaderSearchPanel.vue'
import type {
  ReaderExcerptItem,
  ReaderSidebarTab,
} from '@/features/reader/components/readerSidebarTypes'
import {
  readerPreferenceLimits,
  useReaderPreferences,
} from '@/features/reader/services/readerPreferences'
import { readerFontStack } from '@/features/reader/services/readerStyles'
import {
  backgroundSlotStyle,
  useReaderBackground,
} from '@/features/reader/services/readerBackground'
import { useAutoScroll } from '@/features/reader/services/autoScroll'
import {
  dockReaderWindow,
  isCompanionWindow,
  isDetachedReaderWindow,
  openCompanionWindow,
  openReaderWindow,
  restoreReaderWindowBounds,
  trackReaderWindowBounds,
} from '@/features/reader/services/readerWindows'
import {
  splitTextChaptersWithRules,
  useReaderChapterRules,
} from '@/features/reader/services/chapterRules'
import { findTextMatches, makeSnippet } from '@/features/reader/services/textSearch'
import {
  formatShortcut,
  useReaderCommandHandler,
  type ReaderCommand,
} from '@/features/reader/services/readerCommands'
import { createBookmark, deleteBookmark, listBookmarks } from '@/features/reader/services/bookmarks'
import {
  createReaderNote,
  deleteReaderNote,
  listReaderNotes,
  updateReaderNote,
} from '@/features/reader/services/readerNotes'
import {
  formatCitation,
  normalizeSelectedSearchQuery,
} from '@/features/reader/services/selectionActions'
import { recordReadingSession } from '@/features/stats/services/stats'
import {
  applyContentColors,
  createTermHighlight,
  defaultContentColorSettings,
  deleteTermHighlight,
  exportTermHighlights,
  getContentColorSettings,
  importTermHighlights,
  listTermHighlights,
  saveContentColorSettings,
  updateTermHighlight,
} from '@/features/reader/services/termHighlights'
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
  splitTextParagraphsWithRanges,
  textProgress,
  type TextChapter,
  type TextParagraphRange,
} from '@/features/reader/services/textReader'
import type {
  BookDetail,
  BookFile,
  Bookmark,
  ContentColorSettings,
  Excerpt,
  Highlight,
  HighlightAnnotation,
  ReaderNote,
  TermHighlight,
} from '@/types/app'
import { formatBytes } from '@/utils/format'
import { highlightColorNames, type HighlightColorName } from '@/theme/highlightColors'
import {
  deriveCustomBackgroundPalette,
  readerPaletteCssVars,
  resolveReaderPalette,
} from '@/theme/readerPalettes'
import { useAppearance } from '@/theme/useAppearance'
import Button from '@/components/ui/Button.vue'
import { buttonVariants } from '@/components/ui/buttonStyles'

const route = useRoute()
const bookId = computed(() => String(route.params.id ?? ''))
const detached = isDetachedReaderWindow()
const companion = isCompanionWindow()
const windowBoundsKey = companion ? 'companion' : bookId.value

const COMPANION_TOP_KEY = SettingsKeys.companionAlwaysOnTop
const COMPANION_TASKBAR_KEY = SettingsKeys.companionSkipTaskbar
const COMPANION_DIM_KEY = SettingsKeys.companionDimOnLeave

function loadCompanionFlag(key: string, fallback: boolean): boolean {
  try {
    const raw = getSetting(key)
    return raw === null ? fallback : raw === 'true'
  } catch {
    return fallback
  }
}

function saveCompanionFlag(key: string, value: boolean): void {
  try {
    setSetting(key, String(value))
  } catch {
    // 偏好持久化失败不影响窗口行为。
  }
}

const companionAlwaysOnTop = ref(loadCompanionFlag(COMPANION_TOP_KEY, true))
const companionSkipTaskbar = ref(loadCompanionFlag(COMPANION_TASKBAR_KEY, true))
const companionDimOnLeave = ref(loadCompanionFlag(COMPANION_DIM_KEY, true))
const companionDimmed = ref(false)
const detail = ref<BookDetail | null>(null)
const activeFile = ref<BookFile | null>(null)
const mode = ref<'epub' | 'text' | 'pdf' | null>(null)
const toc = ref<ReaderTocItem[]>([])
const sidebarOpen = ref(false)
const sidebarTab = ref<ReaderSidebarTab>('toc')
const viewer = ref<HTMLDivElement | null>(null)
const pageRef = ref<HTMLElement | null>(null)
const textViewer = ref<HTMLDivElement | null>(null)
const pdfViewer = ref<HTMLDivElement | null>(null)
const textChapters = ref<TextChapter[]>([])
const textSource = ref('')
const textChapterIndex = ref(0)
const paragraphMode = ref(false)
const paragraphIndex = ref(0)
const paragraphSection = ref(0)
const paragraphItems = ref<ReaderParagraph[]>([])
const paragraphLoading = ref(false)
const rsvpActive = ref(false)
const rsvpPaused = ref(false)
const rsvpLoading = ref(false)
const rsvpWords = ref<RsvpWord[]>([])
const rsvpText = ref('')
const rsvpIndex = ref(0)
const rsvpSection = ref(0)
const rsvpEpubChapters = ref<{ value: number; label: string }[]>([])
const rsvpChapter = ref(0)
const rsvpTitle = ref('')
const textPercent = ref(0)
const pdfPage = ref(1)
const pdfPageCount = ref(0)
const pdfOutline = ref<ReaderTocItem[]>([])
const pdfPageInput = ref('1')
const pdfMetadata = ref<PdfMetadata | null>(null)
const pdfInfoOpen = ref(false)
const termHighlights = ref<TermHighlight[]>([])
const termHighlightsOpen = ref(false)
const termInitialTerms = ref('')
const termEditOpen = ref(false)
const termEditGroup = ref<TermHighlight | null>(null)
const termEditInitialTerms = ref('')
const termGroupBusy = ref(false)
const termGroupError = ref<string | null>(null)
const termGroupNotice = ref<string | null>(null)
const contentColorSettings = ref<ContentColorSettings>({ ...defaultContentColorSettings })
const loading = ref(true)
const error = ref<string | null>(null)
const percentage = ref(0)
const currentHref = ref<string | null>(null)
const bookmarks = ref<Bookmark[]>([])
const bookmarkBusy = ref(false)
const bookmarkError = ref<string | null>(null)
const hasLocation = ref(false)
const highlights = ref<Highlight[]>([])
const highlightBusy = ref(false)
const highlightError = ref<string | null>(null)
const selection = ref<ReaderSelection | null>(null)
const selectionColor = ref<HighlightColorName>('yellow')
const editingHighlightId = ref<string | null>(null)
const annotationDraft = ref('')
const excerpts = ref<Excerpt[]>([])
const excerptBusy = ref(false)
const excerptError = ref<string | null>(null)
const editingExcerptId = ref<string | null>(null)
const excerptNoteDraft = ref('')
const readerNotes = ref<ReaderNote[]>([])
const readerNoteBusy = ref(false)
const readerNoteError = ref<string | null>(null)
const editingReaderNoteId = ref<string | null>(null)
const readerNoteDraft = ref('')
const noteComposer = reactive({
  open: false,
  editingId: null as string | null,
  quote: '',
  content: '',
  locatorJson: '',
  rect: undefined as ReaderSelection['rect'],
})
const readerSettingsOpen = ref(false)
const chapterRulesOpen = ref(false)
const moreMenuOpen = ref(false)
const searchOpen = ref(false)
const searchQuery = ref('')
const searchMatches = ref<ReaderSearchMatch[]>([])
const searchActiveIndex = ref(0)
const searchBusy = ref(false)
const searchError = ref<string | null>(null)
const rulerTop = ref(0)
const rulerMaskVersion = ref(0)
let rulerWheelAccumulator = 0
let rulerWheelTarget: number | null = null
let rulerWheelResetTimer: number | null = null
let rulerSnapTimer: number | null = null
let rulerChapterSwitchAt = 0

const RULER_WHEEL_PIXELS_PER_LINE = 120
const rulerHeight = computed(() =>
  Math.max(
    18,
    preferences.value.fontSize * preferences.value.lineHeight * preferences.value.rulerFocusLines,
  ),
)
const rulerLineHeight = computed(() =>
  Math.max(1, preferences.value.fontSize * preferences.value.lineHeight),
)

/** 找聚焦带中心附近真实文本行盒，避免遮罩切在半行上。 */
function nearestTextLineRect(): { top: number; bottom: number; height: number } | null {
  const viewer = textViewer.value
  const page = pageRef.value

  if (!viewer || !page) return null

  const pageRect = page.getBoundingClientRect()
  const viewerRect = viewer.getBoundingClientRect()
  const x = viewerRect.left + viewerRect.width / 2
  const y = pageRect.top + rulerTop.value + rulerHeight.value / 2
  const element = document.elementFromPoint(x, y)
  const paragraph = element?.closest?.('[data-text-start]')

  if (!(paragraph instanceof HTMLElement)) return null

  const range = document.createRange()
  range.selectNodeContents(paragraph)
  const rects = [...range.getClientRects()].filter(
    (rect) => rect.width > 1 && rect.height > 1,
  )

  if (rects.length === 0) return null

  const containing = rects.find((rect) => y >= rect.top && y <= rect.bottom)
  const rect =
    containing ??
    rects.reduce((best, item) =>
      Math.abs((item.top + item.bottom) / 2 - y) <
      Math.abs((best.top + best.bottom) / 2 - y)
        ? item
        : best,
    )

  return { top: rect.top, bottom: rect.bottom, height: rect.height }
}

const textRulerMaskStyle = computed<Record<string, string> | undefined>(() => {
  void rulerMaskVersion.value

  if (!preferences.value.readingRuler || mode.value !== 'text') return undefined

  const viewer = textViewer.value
  const page = pageRef.value

  if (!viewer || !page) return undefined

  const viewerRect = viewer.getBoundingClientRect()
  const pageRect = page.getBoundingClientRect()
  const height = Math.max(1, viewerRect.height)
  const offsetTop = viewerRect.top - pageRect.top
  const lineRect = nearestTextLineRect()
  const fixedTop = rulerTop.value - offsetTop
  const top = Math.min(
    height,
    Math.max(0, lineRect ? lineRect.top - viewerRect.top : fixedTop),
  )
  const clearHeight = lineRect
    ? Math.max(lineRect.height, rulerLineHeight.value) *
      Math.max(1, preferences.value.rulerFocusLines)
    : rulerHeight.value
  const bottom = Math.min(height, Math.max(top, top + clearHeight))
  const dim = Math.min(1, Math.max(0, preferences.value.rulerDimOpacity))
  const gradient = `linear-gradient(to bottom, rgba(0, 0, 0, ${dim}) 0px, rgba(0, 0, 0, ${dim}) ${top}px, rgba(0, 0, 0, 1) ${top}px, rgba(0, 0, 0, 1) ${bottom}px, rgba(0, 0, 0, ${dim}) ${bottom}px, rgba(0, 0, 0, ${dim}) 100%)`

  return {
    maskImage: gradient,
    WebkitMaskImage: gradient,
  }
})

function cancelRulerLineSnap() {
  if (rulerSnapTimer !== null) {
    window.clearTimeout(rulerSnapTimer)
    rulerSnapTimer = null
  }
}

/** 滚动停止后把最近的真实行盒吸附到聚焦带中心。 */
function snapRulerToLine() {
  if (!preferences.value.readingRuler || mode.value !== 'text') return

  const viewer = textViewer.value
  const page = pageRef.value

  if (!viewer || !page) return

  const line = nearestTextLineRect()

  if (!line) return

  const pageRect = page.getBoundingClientRect()
  const bandCenter = pageRect.top + rulerTop.value + rulerHeight.value / 2
  const lineCenter = (line.top + line.bottom) / 2
  const delta = lineCenter - bandCenter

  if (Math.abs(delta) < 1) return

  const maxScroll = Math.max(0, viewer.scrollHeight - viewer.clientHeight)
  const target = Math.min(maxScroll, Math.max(0, viewer.scrollTop + delta))

  if (Math.abs(target - viewer.scrollTop) < 1) return

  viewer.scrollTop = target
  rulerMaskVersion.value += 1
}

function scheduleRulerLineSnap() {
  if (!preferences.value.readingRuler || mode.value !== 'text') return

  cancelRulerLineSnap()
  rulerSnapTimer = window.setTimeout(() => {
    rulerSnapTimer = null
    snapRulerToLine()
  }, 140)
}

const fullscreen = ref(false)
const chromeVisible = ref(true)
let chromeHideTimer: number | null = null
const notice = ref<string | null>(null)
let noticeTimer: number | null = null

const readingSession = {
  bookId: null as string | null,
  startedAt: 0,
  lastTick: 0,
  accumulatedMs: 0,
  charactersRead: 0,
  pagesRead: 0,
  lastTextOffset: 0,
  lastPdfPage: 1,
  timer: null as number | null,
}

const { effectiveTheme } = useAppearance()
const { preferences, updatePreferences, resetPreferences } = useReaderPreferences()
const { chapterRules } = useReaderChapterRules()
const { effective: backgroundEffective, load: loadBackground } = useReaderBackground()

const CURSOR_IDLE_DELAY = 1500
const cursorIdle = ref(false)
let cursorIdleTimer: number | null = null

function resetCursorIdle() {
  if (cursorIdleTimer !== null) {
    window.clearTimeout(cursorIdleTimer)
    cursorIdleTimer = null
  }
  cursorIdle.value = false
}

function markPointerActive() {
  resetCursorIdle()
  if (!preferences.value.autoHideCursor) return
  cursorIdleTimer = window.setTimeout(() => {
    cursorIdleTimer = null
    cursorIdle.value = true
  }, CURSOR_IDLE_DELAY)
}

watch(
  () => preferences.value.autoHideCursor,
  (enabled) => {
    if (enabled) markPointerActive()
    else resetCursorIdle()
  },
)

watch(cursorIdle, (hidden) => {
  if (mode.value === 'epub') {
    adapter.setCursorHidden?.(hidden)
  }
})

const adapter = new EpubReaderAdapter()
const pdfAdapter = new PdfReaderAdapter()

function autoScrollTarget(): HTMLElement | null {
  if (mode.value === 'text') return textViewer.value
  if (mode.value === 'pdf') return pdfViewer.value
  if (mode.value === 'epub' && preferences.value.readerFlow === 'scrolled') {
    return adapter.scrollElement()
  }

  return null
}

async function advanceAfterAutoScroll(): Promise<boolean> {
  if (mode.value === 'text') {
    if (textChapterIndex.value >= textChapters.value.length - 1) return false

    await setTextChapter(textChapterIndex.value + 1, 0)
    return true
  }

  if (mode.value === 'epub' && preferences.value.readerFlow === 'scrolled') {
    const element = adapter.scrollElement()
    const before = element?.scrollHeight ?? 0

    await new Promise((resolve) => window.setTimeout(resolve, 500))

    const next = adapter.scrollElement()
    return (next?.scrollHeight ?? 0) > before
  }

  return false
}

const {
  active: autoScrollActive,
  paused: autoScrollPaused,
  speed: autoScrollSpeed,
  start: startAutoScroll,
  stop: stopAutoScroll,
  pause: pauseAutoScroll,
  toggle: toggleAutoScroll,
  adjustSpeed: adjustAutoScrollSpeed,
} = useAutoScroll({
  getElement: autoScrollTarget,
  onReachEnd: advanceAfterAutoScroll,
  initialSpeed: preferences.value.autoScrollSpeed,
  onSpeedChange: (speed) => updatePreferences({ autoScrollSpeed: speed }),
})

const canAutoScroll = computed(
  () =>
    mode.value === 'text' ||
    mode.value === 'pdf' ||
    (mode.value === 'epub' && preferences.value.readerFlow === 'scrolled'),
)

function pauseAutoScrollOnInteraction() {
  if (autoScrollActive.value) pauseAutoScroll()
}
let unsubscribe: (() => void) | null = null
let unsubscribeSelection: (() => void) | null = null
let saveTimer: number | null = null
let lastLocation: ReaderLocation | null = null
let windowBoundsCleanup: (() => void) | null = null
let textWheelAccumulator = 0
let textWheelResetTimer: number | null = null
let rsvpTimer: number | null = null

const displayPercent = computed(() =>
  mode.value === 'text' ? textPercent.value : percentage.value,
)
const percentLabel = computed(() => {
  const value = displayPercent.value * 100

  // 长书早期不足 1% 时保留一位小数，避免一直显示 0%。
  return value > 0 && value < 1 ? `${value.toFixed(1)}%` : `${Math.round(value)}%`
})
const currentTextChapter = computed(() => textChapters.value[textChapterIndex.value]?.content ?? '')
const currentTextHighlights = computed(() => {
  return highlights.value.flatMap((highlight) => {
    const locator = parseReaderLocator(highlight.locatorJson)

    if (locator?.type !== 'text' || locator.chapter !== textChapterIndex.value) return []

    const length = locator.length ?? 0

    if (length <= 0) return []

    return {
      start: locator.offset,
      end: locator.offset + length,
      color: highlight.color ?? 'yellow',
    }
  })
})

const searchActiveMatch = computed(() => searchMatches.value[searchActiveIndex.value] ?? null)
const textSearchRange = computed(() => {
  const match = searchActiveMatch.value

  if (mode.value !== 'text' || !match || !match.locator || match.locator.type !== 'text') {
    return null
  }

  if (match.locator.chapter !== textChapterIndex.value) return null

  return {
    start: match.locator.offset,
    end: match.locator.offset + (match.locator.length ?? 0),
  }
})

interface TextSegment {
  text: string
  color: string | null
  search?: boolean
}

function buildTextSegments(
  paragraph: TextParagraphRange,
  highlights: Array<{ start: number; end: number; color: string }>,
  searchRange: { start: number; end: number } | null,
): TextSegment[] {
  const boundaries = new Set([paragraph.start, paragraph.end])

  for (const highlight of highlights) {
    const start = Math.max(paragraph.start, highlight.start)
    const end = Math.min(paragraph.end, highlight.end)

    if (start < end) {
      boundaries.add(start)
      boundaries.add(end)
    }
  }

  if (searchRange) {
    const start = Math.max(paragraph.start, searchRange.start)
    const end = Math.min(paragraph.end, searchRange.end)

    if (start < end) {
      boundaries.add(start)
      boundaries.add(end)
    }
  }

  const points = [...boundaries].sort((a, b) => a - b)
  const segments: TextSegment[] = []

  for (let index = 0; index < points.length - 1; index += 1) {
    const start = points[index]!
    const end = points[index + 1]!
    const text = currentTextChapter.value.slice(start, end)

    if (!text) continue

    const search = Boolean(searchRange && searchRange.start <= start && searchRange.end >= end)
    const color = search
      ? null
      : (highlights.find((highlight) => highlight.start <= start && highlight.end >= end)?.color ??
        null)

    segments.push({ text, color, search })
  }

  return segments
}

const textParagraphs = computed(() =>
  splitTextParagraphsWithRanges(currentTextChapter.value).map((paragraph) => ({
    ...paragraph,
    segments: buildTextSegments(paragraph, currentTextHighlights.value, textSearchRange.value),
  })),
)
const textReaderParagraphs = computed<ReaderParagraph[]>(() =>
  textParagraphs.value.map((paragraph, index) => ({
    id: `text-${textChapterIndex.value}-${index}-${paragraph.start}`,
    text: paragraph.text,
    start: paragraph.start,
  })),
)
const paragraphList = computed<ReaderParagraph[]>(() =>
  mode.value === 'text' ? textReaderParagraphs.value : paragraphItems.value,
)
const currentParagraph = computed(() => paragraphList.value[paragraphIndex.value] ?? null)
const paragraphTotal = computed(() => paragraphList.value.length)
const rsvpCurrentWord = computed(() => rsvpWords.value[rsvpIndex.value] ?? null)
const rsvpTotal = computed(() => rsvpWords.value.length)
const rsvpLabel = computed(() => {
  if (mode.value === 'text') return textChapters.value[rsvpChapter.value]?.title ?? '快读'

  if (mode.value === 'epub') {
    return rsvpTitle.value || toc.value[rsvpSection.value]?.label || '快读'
  }

  return '快读'
})
const rsvpChapters = computed(() => {
  if (mode.value === 'epub') return rsvpEpubChapters.value
  if (mode.value !== 'text') return []

  return textChapters.value.map((chapter, index) => ({
    value: index,
    label: chapter.title || `第 ${index + 1} 章`,
  }))
})

const pdfHighlightOverlays = computed<PdfHighlightOverlay[]>(() =>
  highlights.value.flatMap((highlight) => {
    const locator = parseReaderLocator(highlight.locatorJson)

    if (locator?.type !== 'pdf' || locator.start === undefined || !locator.length) return []

    return [
      {
        page: locator.page,
        start: locator.start,
        length: locator.length,
        fill: highlightFill(highlight.color),
      },
    ]
  }),
)
const readerThemeSide = computed<'light' | 'dark'>(() =>
  preferences.value.paletteMode === 'follow' ? effectiveTheme.value : preferences.value.paletteMode,
)
const backgroundSlot = computed(() =>
  backgroundEffective.value.enabled ? backgroundEffective.value[readerThemeSide.value] : null,
)
const backgroundActive = computed(() => Boolean(backgroundSlot.value?.relativePath))
const backgroundLayerStyle = computed(() => backgroundSlotStyle(backgroundSlot.value))
const baseReaderPalette = computed(() =>
  resolveReaderPalette(preferences.value.paletteId, readerThemeSide.value),
)
const readerPalette = computed(() =>
  preferences.value.customBackgroundEnabled
    ? deriveCustomBackgroundPalette(
        baseReaderPalette.value,
        preferences.value.customBackgroundColor,
      )
    : baseReaderPalette.value,
)
const readerThemeVars = computed(() => readerPaletteCssVars(readerPalette.value))
const chromeTopInset = computed(() =>
  companion ? 36 : preferences.value.chromePinned ? 56 : 0,
)
const chromeBottomInset = computed(() =>
  companion ? 34 : preferences.value.chromePinned ? 44 : 0,
)
const panelInsetStyle = computed(() => ({
  top: companion || chromeVisible.value ? `${companion ? 36 : 56}px` : '0px',
  bottom: companion || chromeVisible.value ? `${companion ? 34 : 44}px` : '0px',
}))
const readerContentStyle = computed<ReaderContentStyle>(() => ({
  background: readerPalette.value.background,
  text: readerPalette.value.text,
  heading: readerPalette.value.heading,
  accent: readerPalette.value.accent,
  selection: readerPalette.value.selection,
  fontFamily: readerFontStack(preferences.value.fontFamily),
  fontSize: preferences.value.fontSize,
  fontWeight: preferences.value.fontWeight,
  overrideBookFont: preferences.value.overrideBookFont,
  letterSpacing: preferences.value.letterSpacing,
  lineHeight: preferences.value.lineHeight,
  pageWidth: preferences.value.pageWidth,
  horizontalInset: preferences.value.horizontalInset,
  verticalInset: preferences.value.verticalInset,
  paragraphSpacing: preferences.value.paragraphSpacing,
  firstLineIndent: preferences.value.firstLineIndent,
  wordSpacing: preferences.value.wordSpacing,
  textAlign: preferences.value.textAlign,
  cjkWrapOptimize: preferences.value.cjkWrapOptimize,
  hideScrollbar: preferences.value.hideScrollbar,
  transparentBackground: backgroundActive.value,
  topInset: chromeTopInset.value + preferences.value.verticalInset,
  bottomInset: chromeBottomInset.value + preferences.value.verticalInset,
}))
const readerTextStyle = computed(() => ({
  fontFamily: readerContentStyle.value.fontFamily,
  fontSize: `${readerContentStyle.value.fontSize}px`,
  fontWeight: String(readerContentStyle.value.fontWeight),
  letterSpacing: `${readerContentStyle.value.letterSpacing}px`,
  wordSpacing: `${readerContentStyle.value.wordSpacing}px`,
  lineHeight: String(readerContentStyle.value.lineHeight),
  textAlign: readerContentStyle.value.textAlign,
  overflowWrap: readerContentStyle.value.cjkWrapOptimize
    ? ('break-word' as const)
    : ('normal' as const),
  lineBreak: readerContentStyle.value.cjkWrapOptimize ? ('strict' as const) : undefined,
}))
const textViewerStyle = computed(() => ({
  paddingTop: `${16 + preferences.value.verticalInset}px`,
  paddingBottom: `${chromeBottomInset.value + 16 + preferences.value.verticalInset}px`,
  paddingLeft: `${preferences.value.horizontalInset}px`,
  paddingRight: `${preferences.value.horizontalInset}px`,
  overflowAnchor: 'none' as const,
}))
const pdfViewerStyle = computed(() => ({
  paddingTop: `${chromeTopInset.value + 16 + preferences.value.verticalInset}px`,
  paddingBottom: `${chromeBottomInset.value + 16 + preferences.value.verticalInset}px`,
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
const pdfZoomLabel = computed(() => `${Math.round(preferences.value.pdfZoom * 100)}%`)
const tocItems = computed<ReaderTocItem[]>(() => {
  if (mode.value === 'pdf') return pdfOutline.value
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
const activeTocId = computed<string | null>(() => {
  if (mode.value === 'text') return `text-${textChapterIndex.value}`
  if (mode.value === 'pdf') return findActivePdfTocId(pdfOutline.value, pdfPage.value)

  const href = currentHref.value

  if (!href) return null

  const target = href.split('#')[0]
  return (
    toc.value.find((item) => item.href === href || item.href.split('#')[0] === target)?.id ?? null
  )
})
const highlightGroups = computed(() => {
  const groups = new Map<string, { key: string; label: string; items: Highlight[] }>()

  for (const highlight of highlights.value) {
    const locator = parseReaderLocator(highlight.locatorJson)
    let key = 'ungrouped'
    let label = '本书标注'

    if (locator?.type === 'epub' && locator.href) {
      const target = locator.href.split('#')[0]
      const item = toc.value.find(
        (entry) => entry.href === locator.href || entry.href.split('#')[0] === target,
      )
      key = item?.id ?? target
      label = item?.label ?? target
    } else if (locator?.type === 'text') {
      key = `text-${locator.chapter}`
      label = textChapters.value[locator.chapter]?.title ?? `第 ${locator.chapter + 1} 章`
    } else if (locator?.type === 'pdf') {
      key = `pdf-${locator.page}`
      label = `第 ${locator.page} 页`
    }

    const group = groups.get(key) ?? { key, label, items: [] }
    group.items.push(highlight)
    groups.set(key, group)
  }

  return [...groups.values()]
})

function locatorLabel(locator: ReaderLocator | null): string {
  if (!locator) return '未知位置'

  if (locator.type === 'text') {
    return textChapters.value[locator.chapter]?.title ?? `第 ${locator.chapter + 1} 章`
  }

  if (locator.type === 'pdf') {
    return `第 ${locator.page} 页`
  }

  const target = locator.href?.split('#')[0]

  if (!target) return 'EPUB'

  return (
    toc.value.find((item) => item.href === locator.href || item.href.split('#')[0] === target)
      ?.label ??
    target.split('/').pop() ??
    'EPUB'
  )
}

const excerptItems = computed<ReaderExcerptItem[]>(() =>
  excerpts.value.map((excerpt) => ({
    excerpt,
    label: locatorLabel(excerpt.locatorJson ? parseReaderLocator(excerpt.locatorJson) : null),
  })),
)

const readerNoteGroups = computed(() => {
  const groups = new Map<string, { key: string; label: string; notes: ReaderNote[] }>()

  for (const note of readerNotes.value) {
    const label = locatorLabel(parseReaderLocator(note.locatorJson))
    const key = label
    const group = groups.get(key) ?? { key, label, notes: [] }
    group.notes.push(note)
    groups.set(key, group)
  }

  return [...groups.values()]
})

function beginReadingSession(bookId: string) {
  stopReadingSession()
  const now = Date.now()
  readingSession.bookId = bookId
  readingSession.startedAt = now
  readingSession.lastTick = now
  readingSession.accumulatedMs = 0
  readingSession.charactersRead = 0
  readingSession.pagesRead = 0
  readingSession.lastTextOffset = currentTextCharOffset()
  readingSession.lastPdfPage = pdfAdapter.getPage()
  readingSession.timer = window.setInterval(flushReadingSession, 120_000)
}

function currentTextCharOffset(): number {
  if (mode.value !== 'text' || !textViewer.value) return 0

  const chapterStart = textChapters.value
    .slice(0, textChapterIndex.value)
    .reduce((sum, chapter) => sum + chapter.content.length, 0)
  const elements = [
    ...textViewer.value.querySelectorAll<HTMLElement>('[data-text-start]'),
  ]
  const scrollTop = textViewer.value.scrollTop
  const visible = elements.find(
    (element) => element.offsetTop + element.offsetHeight >= scrollTop,
  )

  if (!visible) return chapterStart

  return chapterStart + (Number(visible.dataset.textStart) || 0)
}

function collectReadingMetrics() {
  if (mode.value === 'text') {
    const offset = currentTextCharOffset()

    if (offset > readingSession.lastTextOffset) {
      readingSession.charactersRead += offset - readingSession.lastTextOffset
    }

    readingSession.lastTextOffset = offset
    return
  }

  if (mode.value === 'pdf') {
    const page = pdfAdapter.getPage()

    if (page > readingSession.lastPdfPage) {
      const pages = page - readingSession.lastPdfPage
      readingSession.pagesRead += pages
      readingSession.charactersRead += pdfAdapter.estimatePageCharacters(pages)
    }

    readingSession.lastPdfPage = page
  }
}

function flushReadingSession() {
  if (!readingSession.bookId) return

  const now = Date.now()

  if (document.visibilityState === 'visible') {
    readingSession.accumulatedMs += Math.max(0, now - readingSession.lastTick)
  }

  readingSession.lastTick = now
  collectReadingMetrics()

  const seconds = Math.floor(readingSession.accumulatedMs / 1000)

  if (seconds >= 5) {
    const bookId = readingSession.bookId
    const startedAt = new Date(readingSession.startedAt).toISOString()
    const endedAt = new Date(now).toISOString()
    const charactersRead = readingSession.charactersRead
    const pagesRead = readingSession.pagesRead

    readingSession.startedAt = now
    readingSession.accumulatedMs = 0
    readingSession.charactersRead = 0
    readingSession.pagesRead = 0

    void recordReadingSession({
      bookId,
      startedAt,
      endedAt,
      durationSeconds: seconds,
      charactersRead,
      pagesRead,
    }).catch(() => {
      // 统计失败不阻断阅读。
    })
  }
}

function stopReadingSession() {
  if (readingSession.bookId) {
    flushReadingSession()
  }

  readingSession.bookId = null
  readingSession.accumulatedMs = 0

  if (readingSession.timer !== null) {
    window.clearInterval(readingSession.timer)
    readingSession.timer = null
  }
}

function onReadingVisibilityChange() {
  if (document.visibilityState === 'hidden') {
    flushReadingSession()
  } else {
    readingSession.lastTick = Date.now()
  }
}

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
    activeFile.value = file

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

    try {
      excerpts.value = await listExcerpts({ bookId: bookId.value })
    } catch {
      excerpts.value = []
    }

    try {
      readerNotes.value = await listReaderNotes(bookId.value)
    } catch {
      readerNotes.value = []
    }

    try {
      termHighlights.value = await listTermHighlights(bookId.value)
    } catch {
      termHighlights.value = []
    }

    try {
      contentColorSettings.value = await getContentColorSettings()
    } catch {
      contentColorSettings.value = { ...defaultContentColorSettings }
    }

    applyTermColoring()

    const queryLocator =
      typeof route.query.locator === 'string' ? parseReaderLocator(route.query.locator) : null

    if (queryLocator) {
      await applyLocator(queryLocator)
    }

    beginReadingSession(bookId.value)
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

function handleBookChange(next: string, previous: string) {
  if (!next || !previous || next === previous) return

  exitRsvp(false)
  exitParagraphMode()
  stopReadingSession()
  closeSearch()
  resetRulerWheelState()
  if (preferences.value.readingRuler) void nextTick(centerRuler)
  flushProgress()
  unsubscribe?.()
  unsubscribeSelection?.()
  unsubscribe = null
  unsubscribeSelection = null
  adapter.destroy()
  pdfAdapter.destroy()
  saveTimer = null
  lastLocation = null

  mode.value = null
  selection.value = null
  currentHref.value = null
  percentage.value = 0
  hasLocation.value = false
  toc.value = []
  pdfOutline.value = []
  pdfPage.value = 1
  pdfPageCount.value = 0
  pdfPageInput.value = '1'
  pdfMetadata.value = null
  pdfInfoOpen.value = false
  termHighlights.value = []
  termHighlightsOpen.value = false
  termInitialTerms.value = ''
  textSource.value = ''
  textChapters.value = []
  textChapterIndex.value = 0
  bookmarks.value = []
  highlights.value = []
  excerpts.value = []
  readerNotes.value = []
  editingReaderNoteId.value = null
  readerNoteDraft.value = ''
  noteComposer.open = false
  editingHighlightId.value = null
  annotationDraft.value = ''
  editingExcerptId.value = null
  excerptNoteDraft.value = ''
  detail.value = null
  activeFile.value = null

  void loadBackground(next)
  void openReader()
}

watch(bookId, handleBookChange)

async function openEpub(relativePath: string) {
  mode.value = 'epub'
  await nextTick()

  if (!viewer.value) {
    throw new Error('阅读器尚未准备好')
  }

  await adapter.open(libraryAssetUrl(relativePath), viewer.value, {
    flow: preferences.value.readerFlow,
  })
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

  mode.value = 'text'
  textSource.value = text
  applyTextChapters()
  textChapterIndex.value = 0
  textPercent.value = 0
  await nextTick()
  updateTextProgress()
}

function applyTextChapters() {
  if (!textSource.value) return

  textChapters.value = splitTextChaptersWithRules(textSource.value, chapterRules.value)
  textChapterIndex.value = Math.min(
    Math.max(0, textChapterIndex.value),
    Math.max(0, textChapters.value.length - 1),
  )
  void nextTick(() => {
    if (textViewer.value) {
      textViewer.value.scrollTop = 0
    }
    updateTextProgress()
  })
}

async function openPdf(relativePath: string) {
  mode.value = 'pdf'
  pdfOutline.value = []
  await nextTick()

  if (!pdfViewer.value) {
    throw new Error('阅读器尚未准备好')
  }

  await pdfAdapter.open(libraryAssetUrl(relativePath), pdfViewer.value)
  pdfAdapter.setZoom(preferences.value.pdfZoom)
  pdfAdapter.setRotation(preferences.value.pdfRotation)
  pdfAdapter.setHighlights(pdfHighlightOverlays.value)
  pdfPageCount.value = pdfAdapter.getPageCount()
  unsubscribe = pdfAdapter.onLocationChange(handlePdfLocation)

  const initial = pdfAdapter.currentLocation()

  if (initial) {
    handlePdfLocation(initial)
  }

  void pdfAdapter
    .getMetadata()
    .then((metadata) => {
      if (mode.value === 'pdf') {
        pdfMetadata.value = metadata
      }
    })
    .catch(() => {
      // 元数据读取失败不影响正文阅读。
    })

  void pdfAdapter
    .getOutline()
    .then((items) => {
      if (mode.value === 'pdf') {
        pdfOutline.value = items
      }
    })
    .catch(() => {
      // 大纲解析失败不影响正文阅读。
    })
}

function zoomPdf(direction: number) {
  const step = readerPreferenceLimits.pdfZoom.step
  const current = preferences.value.pdfZoom
  const next = current + direction * step

  updatePreferences({ pdfZoom: next })
}

function rotatePdf() {
  updatePreferences({ pdfRotation: preferences.value.pdfRotation + 90 })
}

function openPdfInfo() {
  if (mode.value !== 'pdf') return

  moreMenuOpen.value = false
  pdfInfoOpen.value = true
}

function applyTermColoring() {
  if (mode.value === 'text' && textViewer.value) {
    applyContentColors(textViewer.value, termHighlights.value, contentColorSettings.value)
    return
  }

  if (mode.value === 'pdf') {
    pdfAdapter.setContentColors(termHighlights.value, contentColorSettings.value)
    return
  }

  if (mode.value === 'epub') {
    adapter.setContentColors(termHighlights.value, contentColorSettings.value)
  }
}

function openTermHighlights() {
  if (!mode.value) return

  moreMenuOpen.value = false
  termInitialTerms.value = ''
  termHighlightsOpen.value = true
}

function openTermHighlightsFromSelection() {
  const text = selection.value?.text.trim()

  if (!text) return

  termEditGroup.value = null
  termEditInitialTerms.value = text.slice(0, 50)
  termEditOpen.value = true
  cancelSelection()
}

async function reloadTermHighlights() {
  termHighlights.value = await listTermHighlights(bookId.value)
  applyTermColoring()
}

function openCreateTermGroup() {
  termGroupError.value = null
  termEditGroup.value = null
  termEditInitialTerms.value = ''
  termEditOpen.value = true
}

function openEditTermGroup(group: TermHighlight) {
  termGroupError.value = null
  termEditGroup.value = group
  termEditInitialTerms.value = ''
  termEditOpen.value = true
}

async function deleteTermGroup(group: TermHighlight) {
  if (termGroupBusy.value) return

  if (!window.confirm(`删除高亮词「${group.terms.join('、')}」？`)) return

  termGroupBusy.value = true
  termGroupError.value = null

  try {
    await deleteTermHighlight(group.id)
    await reloadTermHighlights()
  } catch (cause) {
    termGroupError.value = toIpcError(cause).message
  } finally {
    termGroupBusy.value = false
  }
}

async function mergeTermGroups() {  if (termGroupBusy.value) return

  const buckets = new Map<string, TermHighlight[]>()

  for (const group of termHighlights.value) {
    const key = `${group.color}|${group.bookId ?? 'global'}`
    const bucket = buckets.get(key) ?? []
    bucket.push(group)
    buckets.set(key, bucket)
  }

  const merges = [...buckets.values()].filter((bucket) => bucket.length > 1)

  if (merges.length === 0) {
    termGroupError.value = '没有同色同作用域的高亮词需要合并。'
    return
  }

  if (!window.confirm(`将 ${merges.length} 组同色高亮词合并？`)) return

  termGroupBusy.value = true
  termGroupError.value = null

  try {
    for (const bucket of merges) {
      const [first, ...rest] = bucket
      if (!first) continue
      const terms: string[] = []

      for (const group of bucket) {
        for (const term of group.terms) {
          if (!terms.some((existing) => existing.toLowerCase() === term.toLowerCase())) {
            terms.push(term)
          }
        }
      }

      await updateTermHighlight(first.id, {
        bookId: first.bookId,
        color: first.color,
        terms,
      })

      for (const group of rest) {
        await deleteTermHighlight(group.id)
      }
    }

    await reloadTermHighlights()
  } catch (cause) {
    termGroupError.value = toIpcError(cause).message
  } finally {
    termGroupBusy.value = false
  }
}

async function splitTermGroup(group: TermHighlight) {
  if (termGroupBusy.value) return

  if (!window.confirm(`把「${group.terms.join('、')}」按词拆分为独立分组？`)) return

  termGroupBusy.value = true
  termGroupError.value = null

  try {
    for (const term of group.terms) {
      await createTermHighlight({
        bookId: group.bookId,
        color: group.color,
        terms: [term],
      })
    }

    await deleteTermHighlight(group.id)
    await reloadTermHighlights()
  } catch (cause) {
    termGroupError.value = toIpcError(cause).message
  } finally {
    termGroupBusy.value = false
  }
}

async function exportTermGroups() {
  if (termGroupBusy.value) return

  termGroupBusy.value = true
  termGroupError.value = null
  termGroupNotice.value = null

  try {
    const result = await exportTermHighlights()

    if (result) {
      termGroupNotice.value = `已导出 ${result.count} 组高亮词。`
    }
  } catch (cause) {
    termGroupError.value = toIpcError(cause).message
  } finally {
    termGroupBusy.value = false
  }
}

async function importTermGroups() {
  if (termGroupBusy.value) return

  termGroupBusy.value = true
  termGroupError.value = null
  termGroupNotice.value = null

  try {
    const imported = await importTermHighlights()

    if (imported !== null) {
      await reloadTermHighlights()
      termGroupNotice.value = `已导入 ${imported} 组高亮词。`
    }
  } catch (cause) {
    termGroupError.value = toIpcError(cause).message
  } finally {
    termGroupBusy.value = false
  }
}

async function onTermGroupSaved() {
  termGroupError.value = null

  try {
    await reloadTermHighlights()
  } catch (cause) {
    termGroupError.value = toIpcError(cause).message
  }
}

function locateTermInText(term: string): boolean {
  const root = textViewer.value

  if (!root) return false

  const needle = term.trim().toLowerCase()

  if (!needle) return false

  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT)
  let node = walker.nextNode()

  while (node) {
    const text = node.textContent ?? ''
    const index = text.toLowerCase().indexOf(needle)

    if (index >= 0) {
      const range = document.createRange()
      range.setStart(node, index)
      range.setEnd(node, index + needle.length)
      const selection = window.getSelection()
      selection?.removeAllRanges()
      selection?.addRange(range)
      const rect = range.getBoundingClientRect()
      const rootRect = root.getBoundingClientRect()
      root.scrollTop += rect.top - rootRect.top - root.clientHeight / 3
      return true
    }

    node = walker.nextNode()
  }

  return false
}

async function locateTermGroup(group: TermHighlight) {
  const term = group.terms[0]

  if (!term) return

  if (!contentColorSettings.value.enabled) {
    await toggleContentColoring()
  }

  if (mode.value === 'text') {
    locateTermInText(term)
    return
  }

  if (mode.value === 'epub') {
    adapter.locateTerm(term)
    return
  }

  if (mode.value === 'pdf') {
    const matches = await pdfAdapter.search(term, 1)
    const match = matches[0]

    if (!match) return

    await applyLocator(match.locator)

    if (match.locator.type === 'pdf') {
      pdfAdapter.setSearchHighlight({
        page: match.locator.page,
        start: match.locator.start ?? 0,
        length: match.locator.length ?? 0,
        fill: readerPalette.value.accent,
      })
    }
  }
}

function onTermHighlightsChanged(groups: TermHighlight[]) {
  termHighlights.value = groups
  applyTermColoring()
}

function onContentColorSettingsChanged(settings: ContentColorSettings) {
  contentColorSettings.value = settings
  applyTermColoring()
}

async function toggleContentColoring() {
  const next = {
    ...contentColorSettings.value,
    enabled: !contentColorSettings.value.enabled,
  }

  contentColorSettings.value = next
  applyTermColoring()

  try {
    contentColorSettings.value = await saveContentColorSettings(next)
    applyTermColoring()
  } catch {
    // 设置保存失败时保留本次会话内的开关状态。
  }
}

function commitPdfPage() {
  const parsed = Number.parseInt(pdfPageInput.value, 10)

  if (!Number.isFinite(parsed)) {
    pdfPageInput.value = String(pdfPage.value)
    return
  }

  const target = Math.min(Math.max(1, parsed), Math.max(1, pdfPageCount.value))
  pdfPageInput.value = String(target)
  void pdfAdapter.goToPage(target).catch(() => {})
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

    if (locator.start !== undefined) {
      pdfAdapter.scrollToOffset(locator.start)
    }

    return
  }

  if (mode.value === 'text' && locator.type === 'text') {
    await setTextChapter(locator.chapter, 0)
    await nextTick()
    scrollTextToOffset(locator.offset)
  }
}

watch(
  () => route.query.locator,
  (value) => {
    if (typeof value !== 'string' || !value) return

    const locator = parseReaderLocator(value)

    if (locator) void applyLocator(locator)
  },
)

function scrollTextToOffset(offset: number) {
  const container = textViewer.value

  if (!container) return

  let target: HTMLElement | null = null

  for (const paragraph of container.querySelectorAll<HTMLElement>('p[data-text-start]')) {
    const start = Number(paragraph.dataset.textStart ?? 0)

    if (start <= offset) {
      target = paragraph
    } else {
      break
    }
  }

  if (!target) return

  const containerRect = container.getBoundingClientRect()
  const targetRect = target.getBoundingClientRect()
  container.scrollTop += targetRect.top - containerRect.top - 24
  updateTextProgress()
}

function handleEpubLocation(location: ReaderLocation) {
  percentage.value = location.percentage
  currentHref.value = location.locator.type === 'epub' ? (location.locator.href ?? null) : null
  scheduleSave(location)
}

function handlePdfLocation(location: ReaderLocation) {
  const nextPage = location.locator.type === 'pdf' ? location.locator.page : 1

  if (nextPage !== pdfPage.value && selection.value?.locator?.type === 'pdf') {
    selection.value = null
  }

  pdfPage.value = nextPage
  pdfPageInput.value = String(pdfPage.value)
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

function currentLocatorJson(): string | null {
  return lastLocation ? JSON.stringify(lastLocation.locator) : null
}

async function openDetachedWindow() {
  if (!isTauriRuntime()) return

  try {
    await openReaderWindow(bookId.value, currentLocatorJson())
  } catch (cause) {
    showNotice(toIpcError(cause).message)
  }
}

async function openCompanion() {
  if (!isTauriRuntime()) return

  try {
    await openCompanionWindow(bookId.value, currentLocatorJson())
  } catch (cause) {
    showNotice(toIpcError(cause).message)
  }
}

function toggleCompanionAlwaysOnTop() {
  if (!companion) return

  companionAlwaysOnTop.value = !companionAlwaysOnTop.value
  saveCompanionFlag(COMPANION_TOP_KEY, companionAlwaysOnTop.value)
  void getCurrentWindow()
    .setAlwaysOnTop(companionAlwaysOnTop.value)
    .catch(() => {})
}

function toggleCompanionSkipTaskbar() {
  if (!companion) return

  companionSkipTaskbar.value = !companionSkipTaskbar.value
  saveCompanionFlag(COMPANION_TASKBAR_KEY, companionSkipTaskbar.value)
  void getCurrentWindow()
    .setSkipTaskbar(companionSkipTaskbar.value)
    .catch(() => {})
}

function toggleCompanionDimOnLeave() {
  companionDimOnLeave.value = !companionDimOnLeave.value
  saveCompanionFlag(COMPANION_DIM_KEY, companionDimOnLeave.value)

  if (!companionDimOnLeave.value) companionDimmed.value = false
}

function onCompanionHeaderPointerDown(event: PointerEvent) {
  if (!companion) return

  const target = event.target as Element | null

  if (target?.closest('button, a, input, textarea, select, [data-no-drag]')) return

  void getCurrentWindow()
    .startDragging()
    .catch(() => {})
}

async function dockToMainWindow() {
  if (!isTauriRuntime()) return

  flushProgress()

  try {
    await dockReaderWindow(bookId.value, currentLocatorJson())
  } catch (cause) {
    showNotice(toIpcError(cause).message)
  }
}

function openSidebar(tab: ReaderSidebarTab) {
  sidebarTab.value = tab
  sidebarOpen.value = true
  readerSettingsOpen.value = false
  revealChrome()
}

function toggleSidebar(tab: ReaderSidebarTab = sidebarTab.value) {
  if (sidebarOpen.value && sidebarTab.value === tab) {
    sidebarOpen.value = false
    return
  }

  openSidebar(tab)
}

function toggleReaderSettings() {
  readerSettingsOpen.value = !readerSettingsOpen.value

  if (readerSettingsOpen.value) {
    sidebarOpen.value = false
    moreMenuOpen.value = false
    revealChrome()
  }
}

function toggleMoreMenu() {
  moreMenuOpen.value = !moreMenuOpen.value

  if (moreMenuOpen.value) {
    revealChrome()
  }
}

let searchTimer: number | null = null
let searchToken = 0

function openSearch() {
  searchOpen.value = true
  sidebarOpen.value = false
  readerSettingsOpen.value = false
  chapterRulesOpen.value = false
  moreMenuOpen.value = false
  revealChrome()
}

function closeSearch() {
  searchOpen.value = false
  searchQuery.value = ''
  searchMatches.value = []
  searchActiveIndex.value = 0
  searchBusy.value = false
  searchError.value = null
  searchToken += 1

  if (searchTimer !== null) {
    window.clearTimeout(searchTimer)
    searchTimer = null
  }

  adapter.clearSearchHighlight()
  pdfAdapter.setSearchHighlight(null)
}

function toggleSearch() {
  if (searchOpen.value) {
    closeSearch()
  } else {
    openSearch()
  }
}

function toggleReadingRuler() {
  updatePreferences({ readingRuler: !preferences.value.readingRuler })
}

function setRulerTop(value: number) {
  const element = pageRef.value

  if (!element) return

  const rect = element.getBoundingClientRect()
  const contentTop = chromeTopInset.value
  const contentBottom = rect.height - chromeBottomInset.value
  const height = rulerHeight.value
  const minTop = contentTop + 4
  const maxTop = Math.max(minTop, contentBottom - height - 4)

  rulerTop.value = Math.min(Math.max(value, minTop), maxTop)
}

function centerRuler() {
  const element = pageRef.value

  if (!element) return

  const rect = element.getBoundingClientRect()
  const contentTop = chromeTopInset.value
  const contentBottom = rect.height - chromeBottomInset.value

  setRulerTop(contentTop + (contentBottom - contentTop - rulerHeight.value) / 2)
  rulerMaskVersion.value += 1
}

function resetRulerWheelState() {
  rulerWheelAccumulator = 0
  rulerWheelTarget = null
  cancelRulerLineSnap()

  if (rulerWheelResetTimer !== null) {
    window.clearTimeout(rulerWheelResetTimer)
    rulerWheelResetTimer = null
  }
}

function scheduleRulerWheelReset() {
  if (rulerWheelResetTimer !== null) window.clearTimeout(rulerWheelResetTimer)

  rulerWheelResetTimer = window.setTimeout(() => {
    rulerWheelResetTimer = null
    rulerWheelAccumulator = 0
    rulerWheelTarget = null
    rulerMaskVersion.value += 1
  }, 220)
}

/** 阅读尺开启时，滚轮按整行推进正文，聚焦带保持居中。 */
function handleRulerWheel(element: HTMLElement, event: WheelEvent): boolean {
  if (!preferences.value.readingRuler) return false

  if (Date.now() - rulerChapterSwitchAt < 600) {
    scheduleRulerWheelReset()
    return true
  }

  const lineHeight = rulerLineHeight.value
  let wheelDelta =
    event.deltaMode === 1
      ? event.deltaY * RULER_WHEEL_PIXELS_PER_LINE
      : event.deltaMode === 2
        ? event.deltaY * Math.max(1, element.clientHeight)
        : event.deltaY

  if (preferences.value.reverseWheel && !event.ctrlKey) wheelDelta = -wheelDelta

  if (
    (rulerWheelAccumulator > 0 && wheelDelta < 0) ||
    (rulerWheelAccumulator < 0 && wheelDelta > 0)
  ) {
    rulerWheelAccumulator = 0
  }

  let wheelLines = 0

  if (Math.abs(wheelDelta) >= RULER_WHEEL_PIXELS_PER_LINE * 0.5) {
    const steps = Math.round(Math.abs(wheelDelta) / RULER_WHEEL_PIXELS_PER_LINE)

    if (steps >= 1) {
      rulerWheelAccumulator = 0
      wheelLines = Math.sign(wheelDelta) * steps
    }
  } else {
    rulerWheelAccumulator += wheelDelta
    wheelLines = Math.trunc(rulerWheelAccumulator / RULER_WHEEL_PIXELS_PER_LINE)
    rulerWheelAccumulator -= wheelLines * RULER_WHEEL_PIXELS_PER_LINE
  }

  if (wheelLines === 0) {
    scheduleRulerWheelReset()
    return true
  }

  const maxScroll = Math.max(0, element.scrollHeight - element.clientHeight)
  const base = rulerWheelTarget ?? element.scrollTop
  const desired = base + wheelLines * lineHeight

  if (mode.value === 'text' && preferences.value.autoNextChapter) {
    if (desired > maxScroll + 1 && textChapterIndex.value < textChapters.value.length - 1) {
      const switched = accumulateTextWheel(desired - maxScroll, 1)

      rulerWheelTarget = maxScroll
      element.scrollTo({ top: maxScroll, behavior: 'smooth' })

      if (switched) {
        rulerChapterSwitchAt = Date.now()
        resetRulerWheelState()
      }

      scheduleRulerWheelReset()
      return true
    }

    if (desired < -1 && textChapterIndex.value > 0) {
      const switched = accumulateTextWheel(-desired, -1)

      rulerWheelTarget = 0
      element.scrollTo({ top: 0, behavior: 'smooth' })

      if (switched) {
        rulerChapterSwitchAt = Date.now()
        resetRulerWheelState()
      }

      scheduleRulerWheelReset()
      return true
    }

    resetTextWheelAccumulator()
  }

  const target = Math.min(maxScroll, Math.max(0, desired))

  rulerWheelTarget = target
  element.scrollTo({ top: target, behavior: 'smooth' })
  scheduleRulerWheelReset()
  return true
}

function stepRulerByLines(element: HTMLElement | null, lines: number): boolean {
  if (!preferences.value.readingRuler || !element) return false

  const lineHeight = rulerLineHeight.value
  const maxScroll = Math.max(0, element.scrollHeight - element.clientHeight)
  const base = rulerWheelTarget ?? element.scrollTop
  const desired = base + lines * lineHeight

  if (mode.value === 'text' && preferences.value.autoNextChapter) {
    if (desired > maxScroll + 1 && textChapterIndex.value < textChapters.value.length - 1) {
      void setTextChapter(textChapterIndex.value + 1, 0)
      return true
    }

    if (desired < -1 && textChapterIndex.value > 0) {
      void setTextChapter(textChapterIndex.value - 1, Number.MAX_SAFE_INTEGER)
      return true
    }
  }

  const target = Math.min(maxScroll, Math.max(0, desired))

  rulerWheelTarget = target
  element.scrollTo({ top: target, behavior: 'smooth' })
  scheduleRulerWheelReset()
  return true
}

function handleReaderPointerMove() {
  markPointerActive()
}

function handleReaderPointerLeave() {
  resetCursorIdle()

  if (companion && companionDimOnLeave.value) companionDimmed.value = true
}

function handleReaderPointerEnter() {
  if (companion) companionDimmed.value = false
}

watch(
  () => preferences.value.readingRuler,
  (enabled) => {
    resetRulerWheelState()
    rulerMaskVersion.value += 1

    if (enabled) void nextTick(centerRuler)
  },
)

watch([rulerHeight, () => preferences.value.rulerFocusLines], () => {
  if (preferences.value.readingRuler) setRulerTop(rulerTop.value)

  rulerMaskVersion.value += 1
})

function clampRuler() {
  if (preferences.value.readingRuler) setRulerTop(rulerTop.value)

  rulerMaskVersion.value += 1
}

function searchTextBook(query: string): ReaderSearchMatch[] {
  const matches: ReaderSearchMatch[] = []

  for (const [index, chapter] of textChapters.value.entries()) {
    const remaining = 200 - matches.length

    if (remaining <= 0) break

    for (const item of findTextMatches(chapter.content, query, remaining)) {
      matches.push({
        id: `text-${index}-${item.offset}`,
        locator: {
          type: 'text',
          chapter: index,
          offset: item.offset,
          length: item.length,
        },
        snippet: makeSnippet(chapter.content, item.offset, item.length),
        label: chapter.title,
      })
    }
  }

  return matches
}

async function runSearch() {
  const query = searchQuery.value.trim()

  if (!searchOpen.value) return

  if (query.length < 2) {
    searchMatches.value = []
    searchActiveIndex.value = 0
    searchBusy.value = false
    searchError.value = null
    return
  }

  const token = ++searchToken
  searchBusy.value = true
  searchError.value = null

  try {
    let matches: ReaderSearchMatch[] = []

    if (mode.value === 'text') {
      matches = searchTextBook(query)
    } else if (mode.value === 'pdf') {
      matches = await pdfAdapter.search(query)
    } else if (mode.value === 'epub') {
      matches = await adapter.search(query)
    }

    if (token !== searchToken) return

    searchMatches.value = matches
    searchActiveIndex.value = 0

    if (matches.length > 0) {
      void selectSearchMatch(0)
    }
  } catch (cause) {
    if (token === searchToken) {
      searchMatches.value = []
      searchError.value = toIpcError(cause).message
    }
  } finally {
    if (token === searchToken) {
      searchBusy.value = false
    }
  }
}

async function selectSearchMatch(index: number) {
  const match = searchMatches.value[index]

  if (!match) return

  searchActiveIndex.value = index
  await applyLocator(match.locator)

  if (match.locator.type === 'epub') {
    adapter.showSearchHighlight(match.locator.cfi)
  } else if (match.locator.type === 'pdf') {
    pdfAdapter.setSearchHighlight({
      page: match.locator.page,
      start: match.locator.start ?? 0,
      length: match.locator.length ?? 0,
      fill: readerPalette.value.accent,
    })
  } else {
    await nextTick()
    textViewer.value?.querySelector('[data-search-match]')?.scrollIntoView({
      block: 'center',
    })
  }
}

function nextSearchMatch() {
  const total = searchMatches.value.length

  if (total === 0) return

  void selectSearchMatch((searchActiveIndex.value + 1) % total)
}

function prevSearchMatch() {
  const total = searchMatches.value.length

  if (total === 0) return

  void selectSearchMatch((searchActiveIndex.value - 1 + total) % total)
}

watch(searchQuery, () => {
  if (!searchOpen.value) return

  if (searchTimer !== null) {
    window.clearTimeout(searchTimer)
  }

  searchTimer = window.setTimeout(() => {
    searchTimer = null
    void runSearch()
  }, 250)
})

function closeTopLayer() {
  if (rsvpActive.value) {
    exitRsvp()
    return
  }

  if (termHighlightsOpen.value) {
    termHighlightsOpen.value = false
  } else if (pdfInfoOpen.value) {
    pdfInfoOpen.value = false
  } else if (searchOpen.value) {
    closeSearch()
  } else if (moreMenuOpen.value) {
    moreMenuOpen.value = false
  } else if (chapterRulesOpen.value) {
    chapterRulesOpen.value = false
  } else if (readerSettingsOpen.value) {
    readerSettingsOpen.value = false
  } else if (sidebarOpen.value) {
    sidebarOpen.value = false
  } else if (selection.value) {
    cancelSelection()
  } else if (paragraphMode.value) {
    exitParagraphMode()
  } else if (autoScrollActive.value) {
    stopAutoScroll()
  }

  if (!preferences.value.chromePinned) {
    scheduleChromeHide(200)
  }
}

function clearChromeHideTimer() {
  if (chromeHideTimer !== null) {
    window.clearTimeout(chromeHideTimer)
    chromeHideTimer = null
  }
}

function hasOpenReaderPanel(): boolean {
  return (
    readerSettingsOpen.value ||
    sidebarOpen.value ||
    chapterRulesOpen.value ||
    moreMenuOpen.value ||
    pdfInfoOpen.value ||
    termHighlightsOpen.value ||
    searchOpen.value
  )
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

async function selectHighlight(highlight: Highlight) {
  const locator = parseReaderLocator(highlight.locatorJson)

  if (locator) {
    await applyLocator(locator)
  }

  openHighlightById(highlight.id)
}

function openHighlightById(id: string) {
  const highlight = highlights.value.find((item) => item.id === id)

  if (!highlight) return

  openSidebar('highlights')
  editingHighlightId.value = highlight.id
  annotationDraft.value = highlight.annotations[0]?.content ?? ''
}

function cancelSelection() {
  selection.value = null
  adapter.clearSelection()
  window.getSelection()?.removeAllRanges()
}

function closestTextParagraph(node: Node | null): HTMLElement | null {
  const element = node instanceof Element ? node : node?.parentElement
  return element?.closest<HTMLElement>('p[data-text-start]') ?? null
}

function captureTextSelection() {
  if (mode.value !== 'text') return

  const browserSelection = window.getSelection()

  if (!browserSelection || browserSelection.rangeCount === 0 || browserSelection.isCollapsed) {
    selection.value = null
    return
  }

  const range = browserSelection.getRangeAt(0)
  const startParagraph = closestTextParagraph(range.startContainer)
  const endParagraph = closestTextParagraph(range.endContainer)

  if (!startParagraph || !endParagraph) return

  const startRange = document.createRange()
  startRange.selectNodeContents(startParagraph)
  startRange.setEnd(range.startContainer, range.startOffset)

  const endRange = document.createRange()
  endRange.selectNodeContents(endParagraph)
  endRange.setEnd(range.endContainer, range.endOffset)

  const start = Number(startParagraph.dataset.textStart ?? 0) + startRange.toString().length
  const end = Number(endParagraph.dataset.textStart ?? 0) + endRange.toString().length

  if (end <= start) return

  const rawText = browserSelection.toString()
  const text = rawText.trim()

  if (!text) return

  const rect = range.getBoundingClientRect()

  selection.value = {
    text,
    rect: {
      left: rect.left,
      top: rect.top,
      right: rect.right,
      bottom: rect.bottom,
      width: rect.width,
      height: rect.height,
    },
    locator: {
      type: 'text',
      chapter: textChapterIndex.value,
      offset: start,
      length: end - start,
    },
  }
}

function capturePdfSelection() {
  if (mode.value !== 'pdf') return

  const viewer = pdfViewer.value
  const shell = viewer?.querySelector<HTMLElement>('[data-pdf-page]')
  const textLayer = shell?.querySelector<HTMLElement>('.textLayer')
  const browserSelection = window.getSelection()

  if (
    !viewer ||
    !shell ||
    !textLayer ||
    !browserSelection ||
    browserSelection.rangeCount === 0 ||
    browserSelection.isCollapsed
  ) {
    selection.value = null
    return
  }

  const range = browserSelection.getRangeAt(0)

  if (!textLayer.contains(range.startContainer) || !textLayer.contains(range.endContainer)) {
    return
  }

  const start = textOffsetAtPoint(textLayer, range.startContainer, range.startOffset)
  const end = textOffsetAtPoint(textLayer, range.endContainer, range.endOffset)

  if (start === null || end === null || end <= start) return

  const text = browserSelection.toString().trim()

  if (!text) return

  const rect = range.getBoundingClientRect()

  selection.value = {
    text,
    rect: {
      left: rect.left,
      top: rect.top,
      right: rect.right,
      bottom: rect.bottom,
      width: rect.width,
      height: rect.height,
    },
    locator: {
      type: 'pdf',
      page: pdfAdapter.getPage(),
      start,
      length: end - start,
    },
  }
}

function selectionLocator(selected: ReaderSelection): ReaderLocator | null {
  return (
    selected.locator ??
    (selected.cfiRange
      ? {
          type: 'epub',
          cfi: selected.cfiRange,
          href: currentHref.value ?? undefined,
        }
      : null)
  )
}

async function addHighlight(color: string): Promise<Highlight | null> {
  const selected = selection.value

  if (!selected || highlightBusy.value) return null

  highlightBusy.value = true
  highlightError.value = null

  try {
    const locator = selectionLocator(selected)

    if (!locator) return null

    const saved = await createHighlight(bookId.value, JSON.stringify(locator), selected.text, color)

    highlights.value = [...highlights.value, saved]

    if (locator.type === 'epub') {
      adapter.addHighlight(locator.cfi, highlightFill(color), () => openHighlightById(saved.id))
    }

    selection.value = null
    adapter.clearSelection()
    window.getSelection()?.removeAllRanges()
    return saved
  } catch (cause) {
    highlightError.value = toIpcError(cause).message
    return null
  } finally {
    highlightBusy.value = false
  }
}

async function highlightSelection() {
  await addHighlight(selectionColor.value)
}

async function annotateSelection() {
  const saved = await addHighlight(selectionColor.value)

  if (saved) {
    openHighlightById(saved.id)
  }
}

function openReaderNoteComposer() {
  const selected = selection.value

  if (!selected) return

  const locator = selectionLocator(selected)

  if (!locator) return

  noteComposer.open = true
  noteComposer.editingId = null
  noteComposer.quote = selected.text.slice(0, 2_000)
  noteComposer.content = ''
  noteComposer.locatorJson = JSON.stringify(locator)
  noteComposer.rect = selected.rect
  selection.value = null
  adapter.clearSelection()
  window.getSelection()?.removeAllRanges()
}

async function saveReaderNoteFromComposer(content: string) {
  if (readerNoteBusy.value) return

  readerNoteBusy.value = true
  readerNoteError.value = null

  try {
    if (noteComposer.editingId) {
      const updated = await updateReaderNote(noteComposer.editingId, content)
      readerNotes.value = readerNotes.value.map((note) =>
        note.id === updated.id ? updated : note,
      )
    } else {
      const created = await createReaderNote({
        bookId: bookId.value,
        locatorJson: noteComposer.locatorJson,
        quote: noteComposer.quote,
        content,
      })
      readerNotes.value = [...readerNotes.value, created]
      openSidebar('notes')
    }

    noteComposer.open = false
  } catch (cause) {
    readerNoteError.value = toIpcError(cause).message
  } finally {
    readerNoteBusy.value = false
  }
}

async function selectReaderNote(note: ReaderNote) {
  const locator = parseReaderLocator(note.locatorJson)

  if (locator) {
    await applyLocator(locator)
  }
}

function editReaderNote(note: ReaderNote) {
  editingReaderNoteId.value = note.id
  readerNoteDraft.value = note.content
}

async function saveReaderNote(note: ReaderNote) {
  if (readerNoteBusy.value) return

  readerNoteBusy.value = true
  readerNoteError.value = null

  try {
    const updated = await updateReaderNote(note.id, readerNoteDraft.value)
    readerNotes.value = readerNotes.value.map((item) =>
      item.id === updated.id ? updated : item,
    )
    editingReaderNoteId.value = null
    readerNoteDraft.value = ''
  } catch (cause) {
    readerNoteError.value = toIpcError(cause).message
  } finally {
    readerNoteBusy.value = false
  }
}

async function deleteReaderNoteItem(note: ReaderNote) {
  if (readerNoteBusy.value) return

  if (!window.confirm('删除这条阅读笔记？')) return

  readerNoteBusy.value = true
  readerNoteError.value = null

  try {
    await deleteReaderNote(note.id)
    readerNotes.value = readerNotes.value.filter((item) => item.id !== note.id)

    if (editingReaderNoteId.value === note.id) {
      editingReaderNoteId.value = null
      readerNoteDraft.value = ''
    }
  } catch (cause) {
    readerNoteError.value = toIpcError(cause).message
  } finally {
    readerNoteBusy.value = false
  }
}

async function createExcerptFromSelection() {  const selected = selection.value

  if (!selected || excerptBusy.value) return

  const locator = selectionLocator(selected)

  if (!locator) return

  excerptBusy.value = true
  excerptError.value = null

  try {
    const saved = await createExcerpt(bookId.value, JSON.stringify(locator), selected.text)

    excerpts.value = [saved, ...excerpts.value]
    selection.value = null
    adapter.clearSelection()
    window.getSelection()?.removeAllRanges()
    openSidebar('excerpts')
    editingExcerptId.value = saved.id
    excerptNoteDraft.value = ''
  } catch (cause) {
    excerptError.value = toIpcError(cause).message
  } finally {
    excerptBusy.value = false
  }
}

async function selectExcerpt(excerpt: Excerpt) {
  const locator = excerpt.locatorJson ? parseReaderLocator(excerpt.locatorJson) : null

  if (locator) {
    await applyLocator(locator)
  }

  openSidebar('excerpts')
  editingExcerptId.value = excerpt.id
  excerptNoteDraft.value = excerpt.note ?? ''
}

async function deleteExcerptItem(excerpt: Excerpt) {
  if (excerptBusy.value) return

  excerptBusy.value = true
  excerptError.value = null

  try {
    await deleteExcerpt(bookId.value, excerpt.id)
    excerpts.value = excerpts.value.filter((item) => item.id !== excerpt.id)

    if (editingExcerptId.value === excerpt.id) {
      editingExcerptId.value = null
      excerptNoteDraft.value = ''
    }
  } catch (cause) {
    excerptError.value = toIpcError(cause).message
  } finally {
    excerptBusy.value = false
  }
}

async function saveExcerptNote(excerpt: Excerpt) {
  if (excerptBusy.value) return

  excerptBusy.value = true
  excerptError.value = null

  try {
    const note = excerptNoteDraft.value.trim()
    const saved = await updateExcerptNote(bookId.value, excerpt.id, note || null)

    excerpts.value = excerpts.value.map((item) => (item.id === saved.id ? saved : item))
    editingExcerptId.value = null
    excerptNoteDraft.value = ''
  } catch (cause) {
    excerptError.value = toIpcError(cause).message
  } finally {
    excerptBusy.value = false
  }
}

function selectionCitation(selected: ReaderSelection): string {
  const title = detail.value?.title?.trim() || '未知书籍'
  const locator = selectionLocator(selected)
  const label = locator ? locatorLabel(locator) : currentLabel.value
  return formatCitation(selected.text, title, label)
}

async function copySelection() {
  const selected = selection.value

  if (!selected) return

  const withCitation = preferences.value.copyWithCitation
  const text = withCitation ? selectionCitation(selected) : selected.text

  try {
    await navigator.clipboard.writeText(text)
  } catch {
    // 剪贴板不可用时保留选区，不打断阅读。
    return
  }

  showNotice(withCitation ? '已复制引用' : '已复制')
  cancelSelection()
}

function showNotice(message: string) {
  notice.value = message

  if (noticeTimer !== null) {
    window.clearTimeout(noticeTimer)
  }

  noticeTimer = window.setTimeout(() => {
    notice.value = null
    noticeTimer = null
  }, 1800)
}

function searchSelection() {
  const selected = selection.value

  if (!selected) return

  const query = normalizeSelectedSearchQuery(selected.text)

  if (!query) return

  openSearch()
  searchQuery.value = query
  void runSearch()
  cancelSelection()
}

async function copyCitation() {
  const selected = selection.value

  if (!selected) return

  const citation = selectionCitation(selected)

  try {
    await navigator.clipboard.writeText(citation)
    showNotice('已复制引用')
  } catch {
    showNotice('复制失败')
    return
  }

  cancelSelection()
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
  if (selection.value?.locator?.type === 'text') {
    selection.value = null
  }
  updateTextProgress()
  scheduleRulerLineSnap()
}

function onPdfScroll() {
  if (selection.value?.locator?.type === 'pdf') {
    selection.value = null
  }
}

function handleReverseWheel(event: WheelEvent) {
  if (!preferences.value.reverseWheel || event.ctrlKey) return
  const target = event.currentTarget as HTMLElement | null

  if (!target) return

  event.preventDefault()
  target.scrollTop -= event.deltaY
}

function resetTextWheelAccumulator() {
  textWheelAccumulator = 0

  if (textWheelResetTimer !== null) {
    window.clearTimeout(textWheelResetTimer)
    textWheelResetTimer = null
  }
}

function accumulateTextWheel(delta: number, direction: 1 | -1): boolean {
  textWheelAccumulator += delta

  if (textWheelAccumulator >= 120) {
    resetTextWheelAccumulator()

    if (direction > 0) void setTextChapter(textChapterIndex.value + 1, 0)
    else void setTextChapter(textChapterIndex.value - 1, Number.MAX_SAFE_INTEGER)

    return true
  }

  if (textWheelResetTimer !== null) window.clearTimeout(textWheelResetTimer)

  textWheelResetTimer = window.setTimeout(() => {
    textWheelResetTimer = null
    textWheelAccumulator = 0
  }, 400)

  return false
}

function onTextViewerWheel(event: WheelEvent) {
  pauseAutoScrollOnInteraction()

  const rulerTarget = textViewer.value

  if (rulerTarget && handleRulerWheel(rulerTarget, event)) {
    event.preventDefault()
    return
  }

  handleReverseWheel(event)

  if (mode.value !== 'text' || !preferences.value.autoNextChapter) return

  const element = textViewer.value

  if (!element) return

  const atBottom = element.scrollTop + element.clientHeight >= element.scrollHeight - 4
  const atTop = element.scrollTop <= 4
  const delta = preferences.value.reverseWheel ? -event.deltaY : event.deltaY

  if (delta > 0 && atBottom && textChapterIndex.value < textChapters.value.length - 1) {
    accumulateTextWheel(delta, 1)
    return
  }

  if (delta < 0 && atTop && textChapterIndex.value > 0) {
    accumulateTextWheel(-delta, -1)
    return
  }

  resetTextWheelAccumulator()
}

function onPdfViewerWheel(event: WheelEvent) {
  pauseAutoScrollOnInteraction()

  const rulerTarget = pdfViewer.value

  if (rulerTarget && handleRulerWheel(rulerTarget, event)) {
    event.preventDefault()
    return
  }

  handleReverseWheel(event)
}

async function setTextChapter(index: number, offset: number) {
  if (textChapters.value.length === 0) return

  resetRulerWheelState()
  selection.value = null
  textChapterIndex.value = Math.min(textChapters.value.length - 1, Math.max(0, index))
  await nextTick()

  if (textViewer.value) {
    textViewer.value.scrollTop =
      offset === Number.MAX_SAFE_INTEGER ? textViewer.value.scrollHeight : offset
  }

  updateTextProgress()
}

function currentTextParagraphIndex(): number {
  const container = textViewer.value

  if (!container) return 0

  const elements = [...container.querySelectorAll<HTMLElement>('p[data-text-start]')]

  if (elements.length === 0) return 0

  const targetTop = container.getBoundingClientRect().top + container.clientHeight * 0.35
  let index = 0

  elements.forEach((element, elementIndex) => {
    if (element.getBoundingClientRect().top <= targetTop) index = elementIndex
  })

  return index
}

function focusTextParagraph(index: number) {
  const paragraph = textParagraphs.value[index]

  if (!paragraph) return

  const element = textViewer.value?.querySelector<HTMLElement>(
    `p[data-text-start="${paragraph.start}"]`,
  )
  element?.scrollIntoView({ block: 'center', behavior: 'smooth' })
}

async function loadEpubParagraphs(sectionIndex: number, index: number) {
  if (mode.value !== 'epub') return

  paragraphLoading.value = true

  try {
    paragraphSection.value = sectionIndex
    paragraphItems.value = await adapter.listParagraphs(sectionIndex)

    const clamped = Math.min(
      Math.max(0, index),
      Math.max(0, paragraphItems.value.length - 1),
    )
    paragraphIndex.value = clamped

    const item = paragraphItems.value[clamped]

    if (item?.cfi) await adapter.displayCfi(item.cfi)
  } finally {
    paragraphLoading.value = false
  }
}

async function toggleParagraphMode() {
  if (paragraphMode.value) {
    exitParagraphMode()
    return
  }

  if (mode.value === 'pdf') {
    showNotice('PDF 暂不支持段落模式')
    return
  }

  if (autoScrollActive.value) stopAutoScroll()

  paragraphMode.value = true

  if (mode.value === 'text') {
    paragraphSection.value = textChapterIndex.value
    paragraphIndex.value = currentTextParagraphIndex()
    await nextTick()
    focusTextParagraph(paragraphIndex.value)
    return
  }

  if (mode.value === 'epub') {
    const section = adapter.currentSectionIndex()
    await loadEpubParagraphs(section >= 0 ? section : 0, 0)
  }
}

function exitParagraphMode() {
  paragraphMode.value = false
  paragraphLoading.value = false
}

async function nextParagraph() {
  if (paragraphLoading.value) return

  if (mode.value === 'text') {
    if (paragraphIndex.value + 1 < textParagraphs.value.length) {
      paragraphIndex.value += 1
      focusTextParagraph(paragraphIndex.value)
      return
    }

    if (textChapterIndex.value < textChapters.value.length - 1) {
      await setTextChapter(textChapterIndex.value + 1, 0)
      paragraphSection.value = textChapterIndex.value
      paragraphIndex.value = 0
      await nextTick()
      focusTextParagraph(0)
      return
    }

    showNotice('已到末尾')
    return
  }

  if (mode.value === 'epub') {
    if (paragraphIndex.value + 1 < paragraphItems.value.length) {
      paragraphIndex.value += 1
      const item = paragraphItems.value[paragraphIndex.value]

      if (item?.cfi) await adapter.displayCfi(item.cfi)
      return
    }

    if (paragraphSection.value + 1 < adapter.sectionCount()) {
      await loadEpubParagraphs(paragraphSection.value + 1, 0)
      return
    }

    showNotice('已到末尾')
  }
}

async function prevParagraph() {
  if (paragraphLoading.value) return

  if (mode.value === 'text') {
    if (paragraphIndex.value > 0) {
      paragraphIndex.value -= 1
      focusTextParagraph(paragraphIndex.value)
      return
    }

    if (textChapterIndex.value > 0) {
      await setTextChapter(textChapterIndex.value - 1, 0)
      paragraphSection.value = textChapterIndex.value
      paragraphIndex.value = Math.max(0, textParagraphs.value.length - 1)
      await nextTick()
      focusTextParagraph(paragraphIndex.value)
      return
    }

    showNotice('已到开头')
    return
  }

  if (mode.value === 'epub') {
    if (paragraphIndex.value > 0) {
      paragraphIndex.value -= 1
      const item = paragraphItems.value[paragraphIndex.value]

      if (item?.cfi) await adapter.displayCfi(item.cfi)
      return
    }

    if (paragraphSection.value > 0) {
      await loadEpubParagraphs(paragraphSection.value - 1, Number.MAX_SAFE_INTEGER)
      return
    }

    showNotice('已到开头')
  }
}

function clearRsvpTimer() {
  if (rsvpTimer !== null) {
    window.clearTimeout(rsvpTimer)
    rsvpTimer = null
  }
}

function loadRsvpWords(text: string, startOffset: number) {
  rsvpText.value = text
  rsvpWords.value = splitRsvpWords(text)

  const index = rsvpWords.value.findIndex((word) => word.end > startOffset)
  rsvpIndex.value = index >= 0 ? index : 0
}

function scheduleRsvpNext() {
  clearRsvpTimer()

  if (!rsvpActive.value || rsvpPaused.value || rsvpLoading.value) return

  const word = rsvpCurrentWord.value

  if (!word) return

  rsvpTimer = window.setTimeout(() => {
    rsvpTimer = null
    advanceRsvp(1)
  }, rsvpWordDuration(word, preferences.value.rsvpWpm, preferences.value.rsvpPunctuationPause))
}

function advanceRsvp(delta: number) {
  if (!rsvpActive.value) return

  const next = rsvpIndex.value + delta

  if (next >= rsvpWords.value.length) {
    void loadNextRsvpSection()
    return
  }

  rsvpIndex.value = Math.max(0, next)
  scheduleRsvpNext()
}

function seekRsvp(index: number) {
  if (!rsvpActive.value) return

  rsvpIndex.value = Math.min(
    Math.max(0, rsvpWords.value.length - 1),
    Math.max(0, Math.round(index)),
  )

  if (!rsvpPaused.value) scheduleRsvpNext()
}

function setRsvpWpm(value: number) {
  updatePreferences({ rsvpWpm: normalizeRsvpWpm(value) })

  if (!rsvpPaused.value) scheduleRsvpNext()
}

function setRsvpFontSize(value: number) {
  updatePreferences({ rsvpFontSize: value })
}

function setRsvpPunctuationPause(value: number) {
  updatePreferences({ rsvpPunctuationPause: value })

  if (!rsvpPaused.value) scheduleRsvpNext()
}

async function selectRsvpChapter(index: number) {
  if (!rsvpActive.value) return

  if (mode.value === 'text') {
    if (index < 0 || index >= textChapters.value.length) return

    rsvpChapter.value = index
    loadRsvpWords(textChapters.value[index]?.content ?? '', 0)

    if (!rsvpPaused.value) scheduleRsvpNext()
    return
  }

  if (mode.value !== 'epub' || index < 0 || index >= adapter.sectionCount()) return

  rsvpSection.value = index
  rsvpLoading.value = true

  try {
    const text = await adapter.sectionText(index)

    if (!text) {
      rsvpPaused.value = true
      showNotice('当前章节没有可快读的文字')
      return
    }

    loadRsvpWords(text, 0)
    rsvpTitle.value = (await adapter.sectionLabel(index)) ?? ''

    if (!rsvpPaused.value) scheduleRsvpNext()
  } catch (cause) {
    rsvpPaused.value = true
    showNotice(toIpcError(cause).message)
  } finally {
    rsvpLoading.value = false
  }
}

function toggleRsvpPause() {
  if (!rsvpActive.value) return

  rsvpPaused.value = !rsvpPaused.value

  if (rsvpPaused.value) clearRsvpTimer()
  else scheduleRsvpNext()
}

async function startRsvp() {
  if (rsvpActive.value) return

  if (mode.value === 'pdf') {
    showNotice('PDF 暂不支持快读')
    return
  }

  if (autoScrollActive.value) stopAutoScroll()
  if (paragraphMode.value) exitParagraphMode()

  rsvpActive.value = true
  rsvpPaused.value = false
  rsvpLoading.value = mode.value === 'epub'

  try {
    if (mode.value === 'text') {
      rsvpChapter.value = textChapterIndex.value
      rsvpTitle.value = ''

      const offset =
        lastLocation?.locator.type === 'text' &&
        lastLocation.locator.chapter === textChapterIndex.value
          ? lastLocation.locator.offset
          : 0

      loadRsvpWords(currentTextChapter.value, offset)
    } else if (mode.value === 'epub') {
      const section = adapter.currentSectionIndex()
      rsvpSection.value = section >= 0 ? section : 0
      rsvpEpubChapters.value = adapter.sectionItems().map((item) => ({
        value: item.index,
        label: item.label,
      }))

      const text = await adapter.sectionText(rsvpSection.value)

      if (!text) {
        exitRsvp(false)
        showNotice('当前章节没有可快读的文字')
        return
      }

      loadRsvpWords(text, 0)
      rsvpTitle.value = (await adapter.sectionLabel(rsvpSection.value)) ?? ''
    }

    if (rsvpWords.value.length === 0) {
      exitRsvp(false)
      showNotice('当前章节没有可快读的文字')
      return
    }

    scheduleRsvpNext()
  } catch (cause) {
    exitRsvp(false)
    showNotice(toIpcError(cause).message)
  } finally {
    rsvpLoading.value = false
  }
}

async function loadNextRsvpSection() {
  if (mode.value === 'text') {
    if (rsvpChapter.value >= textChapters.value.length - 1) {
      finishRsvp()
      return
    }

    rsvpChapter.value += 1
    loadRsvpWords(textChapters.value[rsvpChapter.value]?.content ?? '', 0)
    scheduleRsvpNext()
    return
  }

  if (mode.value === 'epub') {
    if (rsvpSection.value + 1 >= adapter.sectionCount()) {
      finishRsvp()
      return
    }

    rsvpSection.value += 1
    rsvpLoading.value = true

    try {
      const text = await adapter.sectionText(rsvpSection.value)

      if (!text) {
        finishRsvp()
        return
      }

      loadRsvpWords(text, 0)
      rsvpTitle.value = (await adapter.sectionLabel(rsvpSection.value)) ?? ''
    } finally {
      rsvpLoading.value = false
    }

    scheduleRsvpNext()
  }
}

function finishRsvp() {
  clearRsvpTimer()
  rsvpPaused.value = true
  showNotice('已到末尾')
}

function exitRsvp(persistPosition = true) {
  const word = rsvpCurrentWord.value
  const chapter = rsvpChapter.value
  const section = rsvpSection.value

  clearRsvpTimer()
  rsvpActive.value = false
  rsvpPaused.value = false
  rsvpLoading.value = false
  rsvpWords.value = []
  rsvpText.value = ''
  rsvpEpubChapters.value = []
  rsvpIndex.value = 0
  rsvpTitle.value = ''

  if (!persistPosition || !word) return

  if (mode.value === 'text') {
    void applyLocator({ type: 'text', chapter, offset: word.start })
    return
  }

  if (mode.value === 'epub') {
    void (async () => {
      const cfi = await adapter.cfiAtTextOffset(
        section,
        word.start,
        Math.max(1, word.end - word.start),
      )

      if (cfi) await adapter.displayCfi(cfi)
    })()
  }
}

function locateCurrentChapter() {
  sidebarTab.value = 'toc'
}

async function goTo(item: ReaderTocItem) {
  if (mode.value === 'text') {
    const index = Number(item.id.replace('text-', ''))

    if (Number.isInteger(index)) {
      await setTextChapter(index, 0)
    }

    return
  }

  if (mode.value === 'pdf') {
    const page = Number.parseInt(item.href, 10)

    if (Number.isFinite(page)) {
      pdfPageInput.value = String(page)
      await pdfAdapter.goToPage(page)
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
  const rulerLines = Math.max(1, preferences.value.rulerFocusLines)

  if (mode.value === 'pdf') {
    if (stepRulerByLines(pdfViewer.value, rulerLines)) return

    void pdfAdapter.next().catch(() => {})
    return
  }

  if (mode.value === 'text') {
    if (stepRulerByLines(textViewer.value, rulerLines)) return

    scrollText(1)
    return
  }

  void adapter.next().catch(() => {})
}

function prevPage() {
  const rulerLines = Math.max(1, preferences.value.rulerFocusLines)

  if (mode.value === 'pdf') {
    if (stepRulerByLines(pdfViewer.value, -rulerLines)) return

    void pdfAdapter.prev().catch(() => {})
    return
  }

  if (mode.value === 'text') {
    if (stepRulerByLines(textViewer.value, -rulerLines)) return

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

const readerCommands = computed<ReaderCommand[]>(() => [
  {
    id: 'reader.nextPage',
    label: '下一页',
    keys: ['ArrowRight', 'PageDown'],
    when: () =>
      !readerSettingsOpen.value &&
      !chapterRulesOpen.value &&
      !moreMenuOpen.value &&
      !pdfInfoOpen.value &&
      !termHighlightsOpen.value &&
      !selection.value,
    run: nextPage,
  },
  {
    id: 'reader.prevPage',
    label: '上一页',
    keys: ['ArrowLeft', 'PageUp'],
    when: () =>
      !readerSettingsOpen.value &&
      !chapterRulesOpen.value &&
      !moreMenuOpen.value &&
      !pdfInfoOpen.value &&
      !termHighlightsOpen.value &&
      !selection.value,
    run: prevPage,
  },
  {
    id: 'reader.toggleSidebar',
    label: '切换侧栏',
    keys: ['Mod+B'],
    run: toggleSidebar,
  },
  {
    id: 'reader.toggleSettings',
    label: '阅读设置',
    keys: ['Mod+,'],
    run: toggleReaderSettings,
  },
  {
    id: 'reader.search',
    label: '搜索本书',
    keys: ['Mod+F'],
    run: toggleSearch,
  },
  {
    id: 'reader.toggleRuler',
    label: preferences.value.readingRuler ? '关闭阅读尺' : '开启阅读尺',
    keys: [],
    run: toggleReadingRuler,
  },
  {
    id: 'reader.toggleFullscreen',
    label: '全屏',
    keys: ['F11'],
    run: () => {
      void toggleFullscreen()
    },
  },
  {
    id: 'reader.openChapterRules',
    label: '章节规则',
    keys: [],
    when: () => mode.value === 'text',
    run: () => {
      chapterRulesOpen.value = true
    },
  },
  {
    id: 'reader.pdfZoomIn',
    label: '放大 PDF',
    keys: [],
    when: () => mode.value === 'pdf',
    run: () => zoomPdf(1),
  },
  {
    id: 'reader.pdfZoomOut',
    label: '缩小 PDF',
    keys: [],
    when: () => mode.value === 'pdf',
    run: () => zoomPdf(-1),
  },
  {
    id: 'reader.pdfZoomReset',
    label: 'PDF 适应宽度',
    keys: [],
    when: () => mode.value === 'pdf' && preferences.value.pdfZoom !== 1,
    run: () => updatePreferences({ pdfZoom: 1 }),
  },
  {
    id: 'reader.pdfRotate',
    label: '旋转 PDF 90°',
    keys: [],
    when: () => mode.value === 'pdf',
    run: rotatePdf,
  },
  {
    id: 'reader.pdfInfo',
    label: 'PDF 信息',
    keys: [],
    when: () => mode.value === 'pdf',
    run: openPdfInfo,
  },
  {
    id: 'reader.termHighlights',
    label: '内容上色',
    keys: [],
    when: () => mode.value !== null,
    run: openTermHighlights,
  },
  {
    id: 'reader.toggleChromePin',
    label: preferences.value.chromePinned ? '取消固定工具栏' : '固定工具栏',
    keys: [],
    run: toggleChromePin,
  },
  {
    id: 'reader.rsvp',
    label: rsvpActive.value ? '退出快读' : '快读',
    keys: [],
    when: () => mode.value === 'text' || mode.value === 'epub',
    run: () => {
      if (rsvpActive.value) exitRsvp()
      else void startRsvp()
    },
  },
  {
    id: 'reader.paragraphMode',
    label: paragraphMode.value ? '退出段落模式' : '段落模式',
    keys: [],
    when: () => mode.value === 'text' || mode.value === 'epub',
    run: () => {
      if (rsvpActive.value) exitRsvp(false)
      void toggleParagraphMode()
    },
  },
  {
    id: 'reader.autoScroll',
    label: autoScrollActive.value
      ? autoScrollPaused.value
        ? '继续自动滚动'
        : '暂停自动滚动'
      : '自动滚动',
    keys: [],
    when: () => canAutoScroll.value,
    run: () => {
      if (!autoScrollActive.value) {
        if (rsvpActive.value) exitRsvp(false)
        if (paragraphMode.value) exitParagraphMode()
        startAutoScroll()
      } else {
        toggleAutoScroll()
      }
    },
  },
  {
    id: 'reader.toggleFlow',
    label: preferences.value.readerFlow === 'scrolled' ? '翻页阅读' : '滚动阅读',
    keys: [],
    when: () => mode.value === 'epub',
    run: () => {
      updatePreferences({
        readerFlow: preferences.value.readerFlow === 'scrolled' ? 'paginated' : 'scrolled',
      })
    },
  },
  {
    id: 'reader.companionTop',
    label: companionAlwaysOnTop.value ? '取消置顶' : '窗口置顶',
    keys: [],
    when: () => companion,
    run: toggleCompanionAlwaysOnTop,
  },
  {
    id: 'reader.companionTaskbar',
    label: companionSkipTaskbar.value ? '显示任务栏图标' : '隐藏任务栏图标',
    keys: [],
    when: () => companion,
    run: toggleCompanionSkipTaskbar,
  },
  {
    id: 'reader.companionDim',
    label: companionDimOnLeave.value ? '关闭离开弱化' : '开启离开弱化',
    keys: [],
    when: () => companion,
    run: toggleCompanionDimOnLeave,
  },
  {
    id: 'reader.openCompanion',
    label: '伴读窗',
    keys: [],
    when: () => !companion && mode.value !== null,
    run: () => {
      void openCompanion()
    },
  },
  {
    id: 'reader.openWindow',
    label: '独立阅读窗',
    keys: [],
    when: () => !detached && mode.value !== null,
    run: () => {
      void openDetachedWindow()
    },
  },
  {
    id: 'reader.dockWindow',
    label: '收回主窗',
    keys: [],
    when: () => detached,
    run: () => {
      void dockToMainWindow()
    },
  },
  {
    id: 'reader.escape',
    label: '关闭浮层',
    keys: ['Escape'],
    allowInEditable: true,
    run: closeTopLayer,
  },
])

function commandFor(id: string): ReaderCommand {
  return readerCommands.value.find((command) => command.id === id) ?? readerCommands.value[0]!
}

const moreMenuItems = computed<ReaderMoreMenuItem[]>(() => {
  const ids = [
    'reader.toggleSidebar',
    'reader.toggleSettings',
    'reader.search',
    'reader.toggleRuler',
    'reader.openChapterRules',
    'reader.pdfZoomIn',
    'reader.pdfZoomOut',
    'reader.pdfZoomReset',
    'reader.pdfRotate',
    'reader.pdfInfo',
    'reader.termHighlights',
    'reader.rsvp',
    'reader.paragraphMode',
    'reader.autoScroll',
    'reader.toggleFlow',
    'reader.companionTop',
    'reader.companionTaskbar',
    'reader.companionDim',
    'reader.openCompanion',
    'reader.openWindow',
    'reader.dockWindow',
    'reader.toggleFullscreen',
    'reader.toggleChromePin',
  ]

  return ids
    .map((id) => commandFor(id))
    .filter((command) => !command.when || command.when())
    .map((command) => ({
      id: command.id,
      label: command.label,
      shortcut: command.keys[0] ? formatShortcut(command.keys[0]) : '',
      active:
        command.id === 'reader.toggleSidebar'
          ? sidebarOpen.value
          : command.id === 'reader.toggleSettings'
            ? readerSettingsOpen.value
            : command.id === 'reader.search'
              ? searchOpen.value
              : command.id === 'reader.toggleRuler'
                ? preferences.value.readingRuler
                : command.id === 'reader.toggleFullscreen'
                  ? fullscreen.value
                  : command.id === 'reader.toggleChromePin'
                    ? preferences.value.chromePinned
                    : false,
      command,
    }))
})

function onMoreSelect(item: ReaderMoreMenuItem) {
  moreMenuOpen.value = false
  item.command.run()
}

useReaderCommandHandler(() => readerCommands.value)

watch(
  pdfHighlightOverlays,
  (items) => {
    pdfAdapter.setHighlights(items)
  },
  { deep: true },
)

watch(
  () => preferences.value.pdfZoom,
  (zoom) => {
    if (mode.value === 'pdf') {
      pdfAdapter.setZoom(zoom)
    }
  },
)

watch(
  () => preferences.value.readerFlow,
  async (flow) => {
    if (mode.value !== 'epub') return

    if (rsvpActive.value) exitRsvp(false)
    if (paragraphMode.value) exitParagraphMode()

    try {
      await adapter.setFlow(flow)
      renderHighlights()
      applyTermColoring()
    } catch (cause) {
      showNotice(toIpcError(cause).message)
    }
  },
)

watch(
  () => preferences.value.pdfRotation,
  (rotation) => {
    if (mode.value === 'pdf') {
      pdfAdapter.setRotation(rotation)
    }
  },
)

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

  applyTermColoring()
})

watch(
  termHighlights,
  () => {
    applyTermColoring()
  },
  { deep: true },
)

watch(
  contentColorSettings,
  () => {
    applyTermColoring()
  },
  { deep: true },
)

watch(
  () => textParagraphs.value,
  () => {
    if (mode.value === 'text') applyTermColoring()
  },
  { flush: 'post' },
)

watch(
  () => textChapterIndex.value,
  () => {
    if (mode.value === 'text') applyTermColoring()
  },
  { flush: 'post' },
)

watch(effectiveTheme, () => {
  applyTermColoring()
})

watch(
  mode,
  () => {
    if (mode.value) applyTermColoring()
  },
  { flush: 'post' },
)

watch(
  chapterRules,
  () => {
    if (mode.value === 'text') {
      applyTextChapters()
    }
  },
  { deep: true },
)

watch([readerSettingsOpen, sidebarOpen, chapterRulesOpen, moreMenuOpen, pdfInfoOpen, termHighlightsOpen, searchOpen], () => {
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

watch(
  [
    () => preferences.value.chromePinned,
    () => preferences.value.stickyChapterTitle,
    chromeVisible,
  ],
  async () => {
    await nextTick()
    rulerMaskVersion.value += 1
  },
)

onMounted(() => {
  void openReader()
  void loadBackground(bookId.value)
  void syncFullscreen()

  if (detached) {
    void (async () => {
      await restoreReaderWindowBounds(windowBoundsKey)
      windowBoundsCleanup = trackReaderWindowBounds(windowBoundsKey)
    })()
  }

  if (companion) {
    void getCurrentWindow().setAlwaysOnTop(companionAlwaysOnTop.value).catch(() => {})
    void getCurrentWindow().setSkipTaskbar(companionSkipTaskbar.value).catch(() => {})
  }

  if (!companion && !preferences.value.chromePinned) {
    scheduleChromeHide(3000)
  }
  document.addEventListener('fullscreenchange', onFullscreenChange)
  document.addEventListener('visibilitychange', onReadingVisibilityChange)
  window.addEventListener('ripple-reader-pointermove', markPointerActive)
  window.addEventListener('ripple-reader-pointerleave', resetCursorIdle)
  window.addEventListener('ripple-reader-pointerdown', pauseAutoScrollOnInteraction)
  window.addEventListener('ripple-reader-wheel', pauseAutoScrollOnInteraction)
  window.addEventListener('resize', clampRuler)
  adapter.setWheelInterceptor((event) => {
    if (!preferences.value.readingRuler || preferences.value.readerFlow !== 'scrolled') {
      return false
    }

    const element = adapter.scrollElement()

    return element ? handleRulerWheel(element, event) : false
  })
  if (preferences.value.readingRuler) void nextTick(centerRuler)
})

onUnmounted(() => {
  clearChromeHideTimer()
  resetCursorIdle()
  resetTextWheelAccumulator()
  clearRsvpTimer()
  windowBoundsCleanup?.()
  windowBoundsCleanup = null
  if (noticeTimer !== null) {
    window.clearTimeout(noticeTimer)
    noticeTimer = null
  }
  stopReadingSession()
  document.removeEventListener('fullscreenchange', onFullscreenChange)
  document.removeEventListener('visibilitychange', onReadingVisibilityChange)
  window.removeEventListener('ripple-reader-pointermove', markPointerActive)
  window.removeEventListener('ripple-reader-pointerleave', resetCursorIdle)
  window.removeEventListener('ripple-reader-pointerdown', pauseAutoScrollOnInteraction)
  window.removeEventListener('ripple-reader-wheel', pauseAutoScrollOnInteraction)
  window.removeEventListener('resize', clampRuler)
  adapter.setWheelInterceptor(null)
  resetRulerWheelState()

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
    ref="pageRef"
    class="reader-page relative flex h-full min-h-0 flex-col overflow-hidden bg-canvas text-ink"
    :class="{ 'cursor-none': preferences.autoHideCursor && cursorIdle }"
    :style="readerThemeVars"
    @pointermove="handleReaderPointerMove"
    @pointerenter="handleReaderPointerEnter"
    @pointerleave="handleReaderPointerLeave"
  >
    <div
      v-if="backgroundActive && backgroundLayerStyle"
      class="reader-background-layer pointer-events-none absolute inset-0"
      :style="backgroundLayerStyle"
      aria-hidden="true"
    ></div>

    <div
      v-if="companion && companionDimOnLeave"
      data-companion-dim
      class="pointer-events-none absolute inset-0 z-[5] bg-canvas/75 transition-opacity duration-200"
      :class="companionDimmed ? 'opacity-100' : 'opacity-0'"
      aria-hidden="true"
    ></div>

    <template v-if="preferences.readingRuler">
      <template v-if="mode !== 'text'">
        <div
          class="pointer-events-none absolute inset-x-0 top-0 z-[12]"
          :style="{
            height: `${rulerTop}px`,
            backgroundColor: 'var(--ripple-canvas)',
            opacity: 1 - preferences.rulerDimOpacity,
            transition: preferences.rulerTransitionEnabled
              ? 'height 180ms ease, opacity 180ms ease'
              : undefined,
          }"
          aria-hidden="true"
        ></div>
        <div
          class="pointer-events-none absolute inset-x-0 bottom-0 z-[12]"
          :style="{
            top: `${rulerTop + rulerHeight}px`,
            backgroundColor: 'var(--ripple-canvas)',
            opacity: 1 - preferences.rulerDimOpacity,
            transition: preferences.rulerTransitionEnabled
              ? 'top 180ms ease, opacity 180ms ease'
              : undefined,
          }"
          aria-hidden="true"
        ></div>
      </template>
      <div
        data-reader-ruler
        class="pointer-events-none absolute inset-x-0 z-[13]"
        :class="mode === 'text' ? '' : 'border-y border-line/40'"
        :style="{
          top: `${rulerTop}px`,
          height: `${rulerHeight}px`,
          transition: preferences.rulerTransitionEnabled ? 'top 180ms ease' : undefined,
        }"
        aria-hidden="true"
      ></div>
    </template>
    <div
      v-if="!companion && !preferences.chromePinned"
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
      class="absolute inset-x-0 top-0 z-30 flex items-center border-b border-line bg-canvas/95 shadow-sm backdrop-blur transition-all duration-300"
      :class="[
        companion ? 'gap-1 px-2 py-1.5' : 'gap-3 px-4 py-2',
        companion || chromeVisible
          ? 'translate-y-0 opacity-100'
          : 'pointer-events-none -translate-y-full opacity-0',
      ]"
      @mouseenter="onChromeEnter"
      @mouseleave="onChromeLeave"
      @focusin="revealChrome()"
      @pointerdown="onCompanionHeaderPointerDown"
    >
      <template v-if="companion">
        <span class="min-w-0 flex-1 truncate text-xs font-medium">
          {{ detail?.title ?? '伴读' }}
        </span>
        <Button variant="ghost" size="xs" :disabled="loading" @click="toggleReaderSettings">
          Aa
        </Button>
        <Button variant="ghost" size="xs" :disabled="loading" @click="toggleMoreMenu">更多</Button>
        <Button variant="ghost" size="xs" :disabled="loading" @click="dockToMainWindow">收回</Button>
      </template>
      <template v-else>
        <RouterLink v-if="!detached" to="/library" :class="buttonVariants('ghost', 'xs')">
          ← 书库
        </RouterLink>
        <Button v-else variant="ghost" size="xs" :disabled="loading" @click="dockToMainWindow">
          收回主窗
        </Button>
        <span class="min-w-0 flex-1 truncate text-sm font-medium">
          {{ detail?.title ?? '阅读' }}
        </span>
        <Button variant="ghost" size="xs" :disabled="loading" @click="toggleSidebar()"> 侧栏 </Button>
        <Button variant="ghost" size="xs" :disabled="loading" @click="toggleSearch"> 搜索 </Button>
        <Button variant="ghost" size="xs" :disabled="loading" @click="toggleReaderSettings">
          Aa
        </Button>
        <Button
          variant="ghost"
          size="xs"
          :disabled="loading"
          :class="contentColorSettings.enabled ? 'text-accent' : ''"
          title="内容上色"
          aria-label="内容上色"
          :aria-pressed="contentColorSettings.enabled"
          @click="toggleContentColoring"
        >
          上色
        </Button>
        <Button variant="ghost" size="xs" :disabled="loading" @click="toggleMoreMenu"> 更多 </Button>
        <Button
          variant="ghost"
          size="xs"
          :disabled="loading"
          :aria-label="preferences.chromePinned ? '取消固定工具栏' : '固定工具栏'"
          @click="toggleChromePin"
        >
          {{ preferences.chromePinned ? '已固定' : '固定' }}
        </Button>
      </template>
    </header>

    <ReaderMoreMenu
      v-if="moreMenuOpen"
      :items="moreMenuItems"
      @select="onMoreSelect"
      @close="moreMenuOpen = false"
    />

    <ReaderSearchPanel
      v-if="searchOpen"
      :query="searchQuery"
      :matches="searchMatches"
      :active-index="searchActiveIndex"
      :busy="searchBusy"
      :error="searchError"
      @update:query="searchQuery = $event"
      @select="selectSearchMatch"
      @next="nextSearchMatch"
      @prev="prevSearchMatch"
      @close="closeSearch"
    />

    <ReaderSidebar
      v-if="sidebarOpen"
      :tab="sidebarTab"
      :toc-items="tocItems"
      :active-toc-id="activeTocId"
      :bookmarks="bookmarks"
      :highlight-groups="highlightGroups"
      :excerpt-items="excerptItems"
      :reader-notes="readerNotes"
      :reader-note-groups="readerNoteGroups"
      :reader-note-busy="readerNoteBusy"
      :reader-note-error="readerNoteError"
      :editing-reader-note-id="editingReaderNoteId"
      :reader-note-draft="readerNoteDraft"
      :term-groups="termHighlights"
      :content-color-enabled="contentColorSettings.enabled"
      :term-busy="termGroupBusy"
      :term-error="termGroupError"
      :term-notice="termGroupNotice"
      :highlight-colors="readerHighlights"
      :bookmark-busy="bookmarkBusy"
      :can-bookmark="hasLocation"
      :highlight-busy="highlightBusy"
      :excerpt-busy="excerptBusy"
      :bookmark-error="bookmarkError"
      :highlight-error="highlightError"
      :excerpt-error="excerptError"
      :editing-highlight-id="editingHighlightId"
      :annotation-draft="annotationDraft"
      :editing-excerpt-id="editingExcerptId"
      :excerpt-note-draft="excerptNoteDraft"
      :style="panelInsetStyle"
      @update:tab="sidebarTab = $event"
      @close="sidebarOpen = false"
      @select-toc="goTo"
      @locate-current="locateCurrentChapter"
      @add-bookmark="addBookmark"
      @select-bookmark="openBookmark"
      @delete-bookmark="removeBookmark"
      @select-highlight="selectHighlight"
      @delete-highlight="removeHighlight"
      @select-excerpt="selectExcerpt"
      @delete-excerpt="deleteExcerptItem"
      @update:annotation-draft="annotationDraft = $event"
      @update:excerpt-note-draft="excerptNoteDraft = $event"
      @update:reader-note-draft="readerNoteDraft = $event"
      @save-annotation="saveAnnotation"
      @save-excerpt-note="saveExcerptNote"
      @select-reader-note="selectReaderNote"
      @edit-reader-note="editReaderNote"
      @delete-reader-note="deleteReaderNoteItem"
      @save-reader-note="saveReaderNote"
      @create-term-group="openCreateTermGroup"
      @edit-term-group="openEditTermGroup"
      @delete-term-group="deleteTermGroup"
      @select-term-group="locateTermGroup"
      @merge-term-groups="mergeTermGroups"
      @import-term-groups="importTermGroups"
      @export-term-groups="exportTermGroups"
      @toggle-content-color="toggleContentColoring"
      @remove-annotation="removeAnnotation"
      @update-highlight-color="changeHighlightColor"
    />

    <div
      class="relative min-h-0 flex-1 transition-[padding-left] duration-300"
      :class="sidebarOpen ? 'pl-80' : ''"
    >
      <div v-if="mode === 'epub' || mode === null" ref="viewer" class="h-full w-full"></div>

      <div
        v-else-if="mode === 'pdf'"
        ref="pdfViewer"
        class="h-full overflow-auto px-4"
        :class="{
          'reader-hide-scrollbar': preferences.hideScrollbar,
          'bg-pdf': !backgroundActive,
        }"
        :style="pdfViewerStyle"
        @scroll.passive="onPdfScroll"
        @wheel="onPdfViewerWheel"
        @pointerdown="pauseAutoScrollOnInteraction"
        @mouseup="capturePdfSelection"
        @keyup="capturePdfSelection"
      ></div>

      <div
        v-else
        class="flex h-full min-h-0 flex-col"
        :style="{ paddingTop: `${chromeTopInset}px` }"
      >
        <div
          v-if="preferences.stickyChapterTitle"
          class="shrink-0 border-b border-line/60"
          :class="preferences.rulerDimStickyTitle ? '' : 'relative z-[16] bg-canvas'"
          :style="{
            paddingLeft: `${preferences.horizontalInset}px`,
            paddingRight: `${preferences.horizontalInset}px`,
            opacity:
              preferences.readingRuler && preferences.rulerDimStickyTitle
                ? preferences.rulerDimOpacity
                : 1,
            transition: preferences.rulerTransitionEnabled ? 'opacity 180ms ease' : undefined,
          }"
        >
          <h2
            class="mx-auto py-2 text-lg font-medium"
            :style="{
              color: 'var(--ripple-reader-heading)',
              maxWidth: `${preferences.pageWidth}px`,
            }"
          >
            {{ textChapters[textChapterIndex]?.title ?? '' }}
          </h2>
        </div>

        <div
          ref="textViewer"
          data-text-viewer
          class="min-h-0 flex-1 overflow-y-auto"
          :class="{ 'reader-hide-scrollbar': preferences.hideScrollbar }"
          :style="[textViewerStyle, textRulerMaskStyle]"
          @scroll.passive="onTextScroll"
          @wheel="onTextViewerWheel"
          @pointerdown="pauseAutoScrollOnInteraction"
          @mouseup="captureTextSelection"
          @keyup="captureTextSelection"
        >
          <article class="mx-auto" :style="{ maxWidth: `${preferences.pageWidth}px` }">
            <h2
              v-if="!preferences.stickyChapterTitle"
              class="mb-4 text-lg font-medium"
              :style="{ color: 'var(--ripple-reader-heading)' }"
            >
              {{ textChapters[textChapterIndex]?.title ?? '' }}
            </h2>
            <div :style="readerTextStyle">
              <p
                v-for="paragraph in textParagraphs"
                :key="paragraph.start"
                class="whitespace-pre-wrap break-words"
                :data-text-start="paragraph.start"
                :style="{
                  marginBottom: `${preferences.paragraphSpacing}em`,
                  textIndent: preferences.firstLineIndent
                    ? `${preferences.firstLineIndent}em`
                    : undefined,
                }"
              >
                <span
                  v-for="(segment, segmentIndex) in paragraph.segments"
                  :key="segmentIndex"
                  :class="
                    segment.search
                      ? 'rounded-sm bg-accent/20'
                      : segment.color
                        ? 'rounded-sm'
                        : undefined
                  "
                  :style="
                    !segment.search && segment.color
                      ? { backgroundColor: highlightFill(segment.color), color: 'inherit' }
                      : undefined
                  "
                  :data-search-match="segment.search ? 'true' : undefined"
                  v-text="segment.text"
                ></span>
              </p>
            </div>
          </article>
        </div>
      </div>

      <ReaderSettingsPanel
        v-if="readerSettingsOpen"
        :model-value="preferences"
        :theme-side="readerThemeSide"
        :fullscreen="fullscreen"
        :can-edit-chapter-rules="mode === 'text'"
        :style="panelInsetStyle"
        @update:model-value="updatePreferences"
        @close="readerSettingsOpen = false"
        @reset="resetPreferences"
        @open-chapter-rules="chapterRulesOpen = true"
        @toggle-fullscreen="toggleFullscreen"
      />

      <ReaderChapterRulesPanel v-if="chapterRulesOpen" @close="chapterRulesOpen = false" />

      <ReaderPdfInfoPanel
        v-if="pdfInfoOpen && mode === 'pdf'"
        :title="detail?.title ?? 'PDF'"
        :file-name="activeFile?.originalFilename ?? ''"
        :page-count="pdfPageCount"
        :file-size="activeFile?.fileSize ?? 0"
        :metadata="pdfMetadata"
        @close="pdfInfoOpen = false"
      />

      <ReaderTermHighlightPanel
        v-if="termHighlightsOpen && mode"
        :key="termInitialTerms"
        :book-id="bookId"
        :book-title="detail?.title ?? '当前书籍'"
        :initial-terms="termInitialTerms"
        :settings="contentColorSettings"
        @close="termHighlightsOpen = false"
        @change="onTermHighlightsChanged"
        @settings-change="onContentColorSettingsChanged"
      />

      <TermHighlightEditDialog
        v-if="termEditOpen && mode"
        :key="termEditGroup?.id ?? termEditInitialTerms"
        :book-id="bookId"
        :book-title="detail?.title ?? '当前书籍'"
        :group="termEditGroup"
        :initial-terms="termEditInitialTerms"
        @close="termEditOpen = false"
        @saved="onTermGroupSaved"
        @split="splitTermGroup"
      />

      <ReaderNoteComposer
        v-if="noteComposer.open"
        :quote="noteComposer.quote"
        :content="noteComposer.content"
        :busy="readerNoteBusy"
        :error="readerNoteError"
        :rect="noteComposer.rect"
        @save="saveReaderNoteFromComposer"
        @cancel="noteComposer.open = false"
      />

      <ReaderSelectionToolbar
        v-if="selection"
        :selection="selection"
        :colors="readerHighlights"
        :selected-color="selectionColor"
        :busy="highlightBusy || excerptBusy"
        :actions="preferences.selectionActions"
        @copy="copySelection"
        @search="searchSelection"
        @citation="copyCitation"
        @select-color="selectionColor = $event as HighlightColorName"
        @highlight="highlightSelection"
        @excerpt="createExcerptFromSelection"
        @annotate="annotateSelection"
        @note="openReaderNoteComposer"
        @color-term="openTermHighlightsFromSelection"
        @cancel="cancelSelection"
      />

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
    </div>

    <div
      v-if="!companion && !preferences.chromePinned"
      class="absolute inset-x-0 bottom-0 z-20 h-3"
      aria-hidden="true"
      @mouseenter="revealChrome(1200)"
    ></div>

    <footer
      class="absolute inset-x-0 bottom-0 z-30 flex items-center justify-between border-t border-line bg-canvas/95 text-[11px] text-ink/40 shadow-sm backdrop-blur transition-all duration-300"
      :class="[
        companion ? 'gap-2 px-2 py-1' : 'gap-4 px-4 py-1.5',
        companion || chromeVisible
          ? 'translate-y-0 opacity-100'
          : 'pointer-events-none translate-y-full opacity-0',
      ]"
      @mouseenter="onChromeEnter"
      @mouseleave="onChromeLeave"
      @focusin="revealChrome()"
    >
      <span class="flex min-w-0 items-center gap-2">
        <Button variant="ghost" size="xs" :disabled="loading" @click="prevPage">上一页</Button>
        <span v-if="mode === 'pdf'" class="flex items-center gap-1 tabular-nums">
          第
          <input
            v-model="pdfPageInput"
            type="text"
            inputmode="numeric"
            class="w-11 rounded border border-line bg-canvas px-1 py-0.5 text-center text-[11px] text-ink/70 focus:outline-none focus:ring-1 focus:ring-accent"
            aria-label="跳转页码"
            @keydown.enter.prevent="commitPdfPage"
            @blur="commitPdfPage"
          />
          / {{ pdfPageCount }} 页
        </span>
        <span v-else class="min-w-0 truncate">{{ currentLabel }}</span>
      </span>
      <span class="flex shrink-0 items-center gap-3 tabular-nums">
        <span v-if="!companion && mode === 'text'">{{ textWordCount.toLocaleString() }} 字</span>
        <span v-if="!companion && activeFile">{{ formatBytes(activeFile.fileSize) }}</span>
        <span v-if="!companion && mode === 'text'">UTF-8</span>
        <span v-if="!companion && mode === 'pdf'" class="flex items-center gap-1">
          <button
            type="button"
            class="rounded px-1.5 text-ink/45 transition hover:bg-surface-muted hover:text-ink"
            aria-label="缩小 PDF"
            @click="zoomPdf(-1)"
          >
            −
          </button>
          <span class="w-10 text-center">{{ pdfZoomLabel }}</span>
          <button
            type="button"
            class="rounded px-1.5 text-ink/45 transition hover:bg-surface-muted hover:text-ink"
            aria-label="放大 PDF"
            @click="zoomPdf(1)"
          >
            +
          </button>
        </span>
        <span>{{ percentLabel }}</span>
        <span v-if="!companion">{{ modeLabel }}</span>
        <Button variant="ghost" size="xs" :disabled="loading" @click="nextPage">下一页</Button>
      </span>
    </footer>

    <ReaderParagraphBar
      v-if="paragraphMode"
      :text="currentParagraph?.text ?? ''"
      :index="paragraphIndex"
      :total="paragraphTotal"
      :loading="paragraphLoading"
      @prev="prevParagraph"
      @next="nextParagraph"
      @close="exitParagraphMode"
    />

    <ReaderAutoScrollBar
      v-if="autoScrollActive"
      :paused="autoScrollPaused"
      :speed="autoScrollSpeed"
      @toggle="toggleAutoScroll"
      @slower="adjustAutoScrollSpeed(-1)"
      @faster="adjustAutoScrollSpeed(1)"
      @stop="stopAutoScroll"
    />

    <ReaderRsvpOverlay
      v-if="rsvpActive"
      :word="rsvpCurrentWord"
      :words="rsvpWords"
      :text="rsvpText"
      :index="rsvpIndex"
      :total="rsvpTotal"
      :wpm="preferences.rsvpWpm"
      :font-size="preferences.rsvpFontSize"
      :punctuation-pause="preferences.rsvpPunctuationPause"
      :paused="rsvpPaused"
      :loading="rsvpLoading"
      :label="rsvpLabel"
      :chapters="rsvpChapters"
      :chapter-index="rsvpChapter"
      @toggle="toggleRsvpPause"
      @close="exitRsvp()"
      @seek="seekRsvp"
      @set-wpm="setRsvpWpm"
      @set-font-size="setRsvpFontSize"
      @set-punctuation-pause="setRsvpPunctuationPause"
      @select-chapter="selectRsvpChapter"
    />

    <div
      v-if="notice"
      class="pointer-events-none fixed left-1/2 top-14 z-50 -translate-x-1/2 rounded-md border border-line bg-canvas px-3 py-1.5 text-xs text-ink shadow-lg"
      role="status"
    >
      {{ notice }}
    </div>
  </section>
</template>

<style scoped>
.reader-page ::selection {
  background: var(--ripple-reader-selection);
  color: inherit;
}
</style>
