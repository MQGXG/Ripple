import { nextTick } from 'vue'
import type { ReaderLocation, ReaderTocItem } from '../services/readerAdapter'
import type { ReaderSelection } from '../services/readerAdapter'
import type { ReaderPreferences } from '../services/readerPreferences'
import type { TextChapter } from '../services/textReader'
import { textProgress } from '../services/textReader'

type ReaderMode = 'epub' | 'text' | 'pdf' | null

// PDF 单页模式下滚动到底继续滚动时的翻页阈值与冷却，手感对齐文本自动换章。
const PDF_PAGE_TURN_WHEEL_THRESHOLD = 120
const PDF_PAGE_TURN_WHEEL_RESET_MS = 400
const PDF_PAGE_TURN_COOLDOWN_MS = 450
const WHEEL_LINE_PIXELS = 40

interface ReaderPaginationOptions {
  mode: { readonly value: ReaderMode }
  preferences: { readonly value: ReaderPreferences }
  textViewer: { readonly value: HTMLElement | null }
  pdfViewer: { readonly value: HTMLElement | null }
  textChapters: { readonly value: TextChapter[] }
  textChapterIndex: { value: number }
  textPercent: { value: number }
  pdfPageInput: { value: string }
  selection: { value: ReaderSelection | null }
  scheduleSave: (location: ReaderLocation) => void
  resetRulerWheelState: () => void
  scheduleRulerLineSnap: () => void
  stepRulerByLines: (element: HTMLElement | null, lines: number) => boolean
  engine: {
    displayHref: (href: string) => Promise<void>
    next: () => Promise<void>
    prev: () => Promise<void>
  }
  pdf: {
    goToPage: (page: number) => Promise<void>
    next: () => Promise<void>
    prev: () => Promise<void>
  }
}

/**
 * 翻页、目录跳转与文本滚动进度。阅读尺推进由调用方注入。
 */
export function useReaderPagination(options: ReaderPaginationOptions) {
  const {
    mode,
    preferences,
    textViewer,
    pdfViewer,
    textChapters,
    textChapterIndex,
    textPercent,
    pdfPageInput,
    selection,
    scheduleSave,
    resetRulerWheelState,
    scheduleRulerLineSnap,
    stepRulerByLines,
    engine,
    pdf,
  } = options

  let pdfWheelAccumulator = 0
  let pdfWheelResetTimer: number | null = null
  let pdfPageTurnAt = 0

  function resetPdfWheelAccumulator(): void {
    pdfWheelAccumulator = 0

    if (pdfWheelResetTimer !== null) {
      window.clearTimeout(pdfWheelResetTimer)
      pdfWheelResetTimer = null
    }
  }

  function updateTextProgress(): void {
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

  function onTextScroll(): void {
    if (selection.value?.locator?.type === 'text') {
      selection.value = null
    }
    updateTextProgress()
    scheduleRulerLineSnap()
  }

  function onPdfScroll(): void {
    if (selection.value?.locator?.type === 'pdf') {
      selection.value = null
    }
  }

  function accumulatePdfWheel(delta: number, direction: 1 | -1): void {
    pdfWheelAccumulator += delta

    if (pdfWheelAccumulator < PDF_PAGE_TURN_WHEEL_THRESHOLD) {
      if (pdfWheelResetTimer !== null) window.clearTimeout(pdfWheelResetTimer)

      pdfWheelResetTimer = window.setTimeout(() => {
        pdfWheelResetTimer = null
        pdfWheelAccumulator = 0
      }, PDF_PAGE_TURN_WHEEL_RESET_MS)

      return
    }

    resetPdfWheelAccumulator()

    // 翻页渲染期间继续滚动时跳过，避免一次惯性滚动连翻多页。
    if (Date.now() - pdfPageTurnAt < PDF_PAGE_TURN_COOLDOWN_MS) return

    pdfPageTurnAt = Date.now()
    resetRulerWheelState()

    if (direction > 0) void pdf.next().catch(() => {})
    else void pdf.prev().catch(() => {})
  }

  /**
   * PDF 单页模式的自动衔接：页底继续向下滚翻下一页，页顶继续向上滚翻上一页。
   * 整页已完整显示（无滚动空间）时同样生效，作为「看完一页接下一张」的入口。
   */
  function onPdfWheelPaging(event: WheelEvent): void {
    if (mode.value !== 'pdf' || event.ctrlKey) return

    const element = pdfViewer.value

    if (!element) return

    const linePixels =
      event.deltaMode === 1 ? WHEEL_LINE_PIXELS : event.deltaMode === 2 ? element.clientHeight : 1
    const raw = event.deltaY * linePixels
    const delta = preferences.value.reverseWheel ? -raw : raw

    if (delta === 0) return

    const atBottom = element.scrollTop + element.clientHeight >= element.scrollHeight - 4
    const atTop = element.scrollTop <= 4

    if (delta > 0 && atBottom) {
      accumulatePdfWheel(delta, 1)
      return
    }

    if (delta < 0 && atTop) {
      accumulatePdfWheel(-delta, -1)
      return
    }

    resetPdfWheelAccumulator()
  }

  async function setTextChapter(index: number, offset: number): Promise<void> {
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

  async function goTo(item: ReaderTocItem): Promise<void> {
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
        await pdf.goToPage(page)
      }

      return
    }

    try {
      await engine.displayHref(item.href)
    } catch {
      // 目录项失效时保持当前页。
    }
  }

  function scrollText(direction: 1 | -1): void {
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

  function nextPage(): void {
    const rulerLines = Math.max(1, preferences.value.rulerFocusLines)

    if (mode.value === 'pdf') {
      if (stepRulerByLines(pdfViewer.value, rulerLines)) return

      void pdf.next().catch(() => {})
      return
    }

    if (mode.value === 'text') {
      if (stepRulerByLines(textViewer.value, rulerLines)) return

      scrollText(1)
      return
    }

    void engine.next().catch(() => {})
  }

  function prevPage(): void {
    const rulerLines = Math.max(1, preferences.value.rulerFocusLines)

    if (mode.value === 'pdf') {
      if (stepRulerByLines(pdfViewer.value, -rulerLines)) return

      void pdf.prev().catch(() => {})
      return
    }

    if (mode.value === 'text') {
      if (stepRulerByLines(textViewer.value, -rulerLines)) return

      scrollText(-1)
      return
    }

    void engine.prev().catch(() => {})
  }

  return {
    updateTextProgress,
    onTextScroll,
    onPdfScroll,
    onPdfWheelPaging,
    setTextChapter,
    goTo,
    nextPage,
    prevPage,
    scrollText,
  }
}
