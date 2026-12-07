import { describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { defaultReaderPreferences } from '@/features/reader/services/readerPreferences'
import { useReaderPagination } from '@/features/reader/composables/useReaderPagination'
import type { ReaderTocItem } from '@/features/reader/services/readerAdapter'

function scroller(scrollTop = 50): HTMLElement {
  const element = document.createElement('div')
  Object.defineProperty(element, 'scrollTop', { value: scrollTop, writable: true })
  Object.defineProperty(element, 'scrollHeight', { value: 500 })
  Object.defineProperty(element, 'clientHeight', { value: 100 })
  element.scrollBy = vi.fn()

  return element
}

function setup(mode: 'epub' | 'text' | 'pdf' = 'text') {
  const textViewer = scroller()
  const pdfViewer = scroller()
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
})
