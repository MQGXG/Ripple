import { describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { defaultReaderPreferences } from '@/features/reader/services/readerPreferences'
import { useReaderPagination } from '@/features/reader/composables/useReaderPagination'
import type { ReaderTocItem } from '@/features/reader/services/readerAdapter'

function scroller(scrollTop = 50, scrollHeight = 500, clientHeight = 100): HTMLElement {
  const element = document.createElement('div')
  Object.defineProperty(element, 'scrollTop', { value: scrollTop, writable: true })
  Object.defineProperty(element, 'scrollHeight', { value: scrollHeight })
  Object.defineProperty(element, 'clientHeight', { value: clientHeight })
  element.scrollBy = vi.fn()

  return element
}

function setup(
  mode: 'epub' | 'text' | 'pdf' = 'text',
  pdfMetrics?: { scrollTop?: number; scrollHeight?: number; clientHeight?: number },
) {
  const textViewer = scroller()
  const pdfViewer = scroller(
    pdfMetrics?.scrollTop ?? 50,
    pdfMetrics?.scrollHeight ?? 500,
    pdfMetrics?.clientHeight ?? 100,
  )
  const scheduleSave = vi.fn()
  const selection = ref(null)
  const textPercent = ref(0)
  const textChapterIndex = ref(0)
  const pdfPageInput = ref('1')
  const engine = {
    displayHref: vi.fn(async () => {}),
    next: vi.fn(async () => {}),
    prev: vi.fn(async () => {}),
  }
  const pdf = {
    goToPage: vi.fn(async () => {}),
    next: vi.fn(async () => {}),
    prev: vi.fn(async () => {}),
  }

  return {
    textViewer,
    pdfViewer,
    scheduleSave,
    selection,
    textPercent,
    textChapterIndex,
    pdfPageInput,
    engine,
    pdf,
    bridge: useReaderPagination({
      mode: ref<'epub' | 'text' | 'pdf' | null>(mode),
      preferences: ref({ ...defaultReaderPreferences, readingRuler: false }),
      textViewer: ref(textViewer),
      pdfViewer: ref(pdfViewer),
      textChapters: ref([
        { title: '第一章', content: 'a' },
        { title: '第二章', content: 'b' },
      ]),
      textChapterIndex,
      textPercent,
      pdfPageInput,
      selection,
      scheduleSave,
      resetRulerWheelState: vi.fn(),
      scheduleRulerLineSnap: vi.fn(),
      stepRulerByLines: () => false,
      engine,
      pdf,
    }),
  }
}

describe('useReaderPagination', () => {
  it('reports text progress and schedules a save', () => {
    const { bridge, textPercent, scheduleSave } = setup('text')

    bridge.updateTextProgress()

    expect(textPercent.value).toBeGreaterThan(0)
    expect(scheduleSave).toHaveBeenCalledWith({
      locator: { type: 'text', chapter: 0, offset: 50 },
      percentage: textPercent.value,
    })
  })

  it('clamps chapter changes and resets the scroll position', async () => {
    const { bridge, textChapterIndex, textViewer } = setup('text')

    await bridge.setTextChapter(9, 0)

    expect(textChapterIndex.value).toBe(1)
    expect(textViewer.scrollTop).toBe(0)
  })

  it('jumps to text and PDF table of contents entries', async () => {
    const text = setup('text')
    await text.bridge.goTo({ id: 'text-1', label: '第二章', href: '', level: 0 })
    expect(text.textChapterIndex.value).toBe(1)

    const pdf = setup('pdf')
    const item: ReaderTocItem = { id: 'pdf-3', label: '第 3 页', href: '3', level: 0 }
    await pdf.bridge.goTo(item)
    expect(pdf.pdfPageInput.value).toBe('3')
    expect(pdf.pdf.goToPage).toHaveBeenCalledWith(3)
  })

  it('falls back to scrolling text page by page', () => {
    const { bridge, textViewer } = setup('text')

    bridge.nextPage()

    expect(textViewer.scrollBy).toHaveBeenCalledWith({
      top: 90,
      behavior: 'smooth',
    })
  })

  it('delegates PDF paging to the adapter', () => {
    const { bridge, pdf } = setup('pdf')

    bridge.nextPage()
    bridge.prevPage()

    expect(pdf.next).toHaveBeenCalledOnce()
    expect(pdf.prev).toHaveBeenCalledOnce()
  })

  it('clears a stale text selection on scroll', () => {
    const { bridge, selection } = setup('text')
    selection.value = { text: 'x', locator: { type: 'text', chapter: 0, offset: 0 } } as never

    bridge.onTextScroll()

    expect(selection.value).toBeNull()
  })

  describe('PDF 自动衔接', () => {
    function wheel(deltaY: number): WheelEvent {
      return { deltaY, deltaMode: 0, ctrlKey: false } as unknown as WheelEvent
    }

    it('在页底继续向下滚动时翻到下一页', () => {
      const { bridge, pdf } = setup('pdf', { scrollTop: 400 })

      bridge.onPdfWheelPaging(wheel(60))
      expect(pdf.next).not.toHaveBeenCalled()

      bridge.onPdfWheelPaging(wheel(60))
      expect(pdf.next).toHaveBeenCalledOnce()
    })

    it('在页顶继续向上滚动时翻到上一页', () => {
      const { bridge, pdf } = setup('pdf', { scrollTop: 0 })

      bridge.onPdfWheelPaging(wheel(-60))
      expect(pdf.prev).not.toHaveBeenCalled()

      bridge.onPdfWheelPaging(wheel(-60))
      expect(pdf.prev).toHaveBeenCalledOnce()
    })

    it('页内滚动未到边界时不翻页', () => {
      const { bridge, pdf } = setup('pdf')

      for (let index = 0; index < 5; index += 1) bridge.onPdfWheelPaging(wheel(200))

      expect(pdf.next).not.toHaveBeenCalled()
      expect(pdf.prev).not.toHaveBeenCalled()
    })

    it('整页完整显示时向下滚动同样翻页', () => {
      const { bridge, pdf } = setup('pdf', {
        scrollTop: 0,
        scrollHeight: 400,
        clientHeight: 400,
      })

      bridge.onPdfWheelPaging(wheel(120))

      expect(pdf.next).toHaveBeenCalledOnce()
    })

    it('冷却期内不会连续翻页', () => {
      const { bridge, pdf } = setup('pdf', { scrollTop: 400 })

      bridge.onPdfWheelPaging(wheel(200))
      bridge.onPdfWheelPaging(wheel(200))

      expect(pdf.next).toHaveBeenCalledOnce()
    })

    it('非 PDF 模式或按住 Ctrl 时不参与翻页', () => {
      const text = setup('text', { scrollTop: 400 })
      text.bridge.onPdfWheelPaging(wheel(200))
      expect(text.pdf.next).not.toHaveBeenCalled()

      const pdf = setup('pdf', { scrollTop: 400 })
      pdf.bridge.onPdfWheelPaging({ ...wheel(200), ctrlKey: true } as unknown as WheelEvent)
      expect(pdf.pdf.next).not.toHaveBeenCalled()
    })
  })
})
