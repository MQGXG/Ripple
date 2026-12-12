import { nextTick, watch, type Ref } from 'vue'
import type { ReaderLocation, ReaderLocator, ReaderSelection } from '../services/readerAdapter'
import type { EpubReaderAdapter } from '../services/readerAdapter'
import type { PdfReaderAdapter } from '../services/pdfReader'
import { parseReaderLocator } from '../services/readerUtils'
import type { ReaderPaletteColors } from '@/theme/readerPalettes'
import type { HighlightColorName } from '@/theme/highlightColors'

type ReaderMode = 'epub' | 'text' | 'pdf' | null

interface ReaderLocatorBridgeOptions {
  mode: Ref<ReaderMode>
  textViewer: Ref<HTMLDivElement | null>
  pdfPage: Ref<number>
  pdfPageCount: Ref<number>
  pdfPageInput: Ref<string>
  percentage: Ref<number>
  currentHref: Ref<string | null>
  selection: Ref<ReaderSelection | null>
  getAdapter: () => EpubReaderAdapter
  getPdfAdapter: () => PdfReaderAdapter
  getPalette: () => ReaderPaletteColors
  setTextChapter: (chapter: number, offset: number) => Promise<void>
  updateTextProgress: () => void
  scheduleSave: (location: ReaderLocation) => void
  routeQueryLocator: () => unknown
}

/**
 * 阅读器定位桥接：把 locator 应用到 EPUB / 文本 / PDF，并把引擎位置回写到进度状态。
 * 页面只负责组合，具体定位细节集中在这里，避免 ReaderPage 继续膨胀。
 */
export function useReaderLocatorBridge(options: ReaderLocatorBridgeOptions) {
  const {
    mode,
    textViewer,
    pdfPage,
    pdfPageCount,
    pdfPageInput,
    percentage,
    currentHref,
    selection,
    getAdapter,
    getPdfAdapter,
    getPalette,
    setTextChapter,
    updateTextProgress,
    scheduleSave,
    routeQueryLocator,
  } = options

  async function applyLocator(locator: ReaderLocator): Promise<void> {
    if (mode.value === 'epub' && locator.type === 'epub') {
      try {
        await getAdapter().display(locator)
      } catch {
        // 旧定位失效时从当前页继续，不阻断阅读。
      }
      return
    }

    if (mode.value === 'pdf' && locator.type === 'pdf') {
      const pdfAdapter = getPdfAdapter()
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

  function scrollTextToOffset(offset: number): void {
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

  function handleEpubLocation(location: ReaderLocation): void {
    percentage.value = location.percentage
    currentHref.value = location.locator.type === 'epub' ? (location.locator.href ?? null) : null
    scheduleSave(location)
  }

  function handlePdfLocation(location: ReaderLocation): void {
    const nextPage = location.locator.type === 'pdf' ? location.locator.page : 1

    if (nextPage !== pdfPage.value && selection.value?.locator?.type === 'pdf') {
      selection.value = null
    }

    pdfPage.value = nextPage
    pdfPageInput.value = String(pdfPage.value)
    percentage.value = location.percentage
    scheduleSave(location)
  }

  function highlightFill(name: string | null): string {
    const palette = getPalette()
    const fallback = palette.highlight.yellow
    return palette.highlight[name as HighlightColorName] ?? fallback
  }

  watch(routeQueryLocator, (value) => {
    if (typeof value !== 'string' || !value) return

    const locator = parseReaderLocator(value)

    if (locator) void applyLocator(locator)
  })

  return { applyLocator, handleEpubLocation, handlePdfLocation, highlightFill }
}
