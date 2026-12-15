import { ref } from 'vue'
import { textOffsetAtPoint } from '../services/pdfText'
import type { ReaderLocator, ReaderSelection } from '../services/readerAdapter'

type ReaderMode = 'epub' | 'text' | 'pdf' | null

interface ReaderSelectionOptions {
  mode: { readonly value: ReaderMode }
  textChapterIndex: { readonly value: number }
  pdfViewer: { readonly value: HTMLElement | null }
  pdfPage: () => number
  currentHref: () => string | null
  clearAdapterSelection: () => void
}

/**
 * 文本/PDF 选区捕获与定位。EPUB 选区由适配器回调直接写入 selection。
 */
export function useReaderSelection(options: ReaderSelectionOptions) {
  const { mode, textChapterIndex, pdfViewer, pdfPage, currentHref, clearAdapterSelection } = options
  const selection = ref<ReaderSelection | null>(null)

  function closestTextAnchor(node: Node | null): HTMLElement | null {
    const element = node instanceof Element ? node : node?.parentElement
    return element?.closest<HTMLElement>('[data-run-start], p[data-text-start]') ?? null
  }

  function anchorStart(element: HTMLElement): number {
    if (element.dataset.runStart !== undefined) return Number(element.dataset.runStart)
    return Number(element.dataset.textStart ?? 0)
  }

  function captureTextSelection(): void {
    if (mode.value !== 'text') return

    const browserSelection = window.getSelection()

    if (!browserSelection || browserSelection.rangeCount === 0 || browserSelection.isCollapsed) {
      selection.value = null
      return
    }

    const range = browserSelection.getRangeAt(0)
    const startParagraph = closestTextAnchor(range.startContainer)
    const endParagraph = closestTextAnchor(range.endContainer)

    if (!startParagraph || !endParagraph) return

    const startRange = document.createRange()
    startRange.selectNodeContents(startParagraph)
    startRange.setEnd(range.startContainer, range.startOffset)

    const endRange = document.createRange()
    endRange.selectNodeContents(endParagraph)
    endRange.setEnd(range.endContainer, range.endOffset)

    const start = anchorStart(startParagraph) + startRange.toString().length
    const end = anchorStart(endParagraph) + endRange.toString().length

    if (end <= start) return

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
        type: 'text',
        chapter: textChapterIndex.value,
        offset: start,
        length: end - start,
      },
    }
  }

  function capturePdfSelection(): void {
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
        page: pdfPage(),
        start,
        length: end - start,
      },
    }
  }

  function locatorOf(selected: ReaderSelection): ReaderLocator | null {
    return (
      selected.locator ??
      (selected.cfiRange
        ? {
            type: 'epub',
            cfi: selected.cfiRange,
            href: currentHref() ?? undefined,
          }
        : null)
    )
  }

  function cancel(): void {
    selection.value = null
    clearAdapterSelection()
    window.getSelection()?.removeAllRanges()
  }

  return { selection, captureTextSelection, capturePdfSelection, locatorOf, cancel }
}
