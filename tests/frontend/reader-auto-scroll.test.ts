import { describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { defaultReaderPreferences } from '@/features/reader/services/readerPreferences'
import { useReaderAutoScroll } from '@/features/reader/composables/useReaderAutoScroll'

function setup(mode: 'epub' | 'text' | 'pdf', flow: 'paginated' | 'scrolled' = 'scrolled') {
  const textViewer = document.createElement('div')
  const pdfViewer = document.createElement('div')
  const epubElement = document.createElement('div')
  const setTextChapter = vi.fn(async () => {})

  const bridge = useReaderAutoScroll({
    mode: ref<'epub' | 'text' | 'pdf' | null>(mode),
    preferences: ref({ ...defaultReaderPreferences, readerFlow: flow }),
    textViewer: ref<HTMLElement | null>(textViewer),
    pdfViewer: ref<HTMLElement | null>(pdfViewer),
    textChapters: ref([
      { title: '一', content: 'a' },
      { title: '二', content: 'b' },
    ]),
    textChapterIndex: ref(0),
    setTextChapter,
    updatePreferences: vi.fn(),
    epubScrollElement: () => epubElement,
  })

  return { bridge, textViewer, pdfViewer, epubElement, setTextChapter }
}

describe('useReaderAutoScroll', () => {
  it('resolves the scroll target per mode', () => {
    const text = setup('text')
    expect(text.bridge.target()).toBe(text.textViewer)

    const pdf = setup('pdf')
    expect(pdf.bridge.target()).toBe(pdf.pdfViewer)

    const epub = setup('epub', 'scrolled')
    expect(epub.bridge.target()).toBe(epub.epubElement)

    const paginated = setup('epub', 'paginated')
    expect(paginated.bridge.target()).toBeNull()
  })

  it('advances to the next text chapter when available', async () => {
    const { bridge, setTextChapter } = setup('text')

    await expect(bridge.advanceAfterScroll()).resolves.toBe(true)
    expect(setTextChapter).toHaveBeenCalledWith(1, 0)
  })

  it('does not advance past the last text chapter', async () => {
    const bridge = useReaderAutoScroll({
      mode: ref<'epub' | 'text' | 'pdf' | null>('text'),
      preferences: ref({ ...defaultReaderPreferences, readerFlow: 'scrolled' }),
      textViewer: ref(document.createElement('div')),
      pdfViewer: ref(null),
      textChapters: ref([{ title: '一', content: 'a' }]),
      textChapterIndex: ref(0),
      setTextChapter: vi.fn(async () => {}),
      updatePreferences: vi.fn(),
      epubScrollElement: () => null,
    })

    await expect(bridge.advanceAfterScroll()).resolves.toBe(false)
  })

  it('enables auto scroll for text, PDF and scrolled EPUB', () => {
    expect(setup('text').bridge.canAutoScroll.value).toBe(true)
    expect(setup('pdf').bridge.canAutoScroll.value).toBe(true)
    expect(setup('epub', 'scrolled').bridge.canAutoScroll.value).toBe(true)
    expect(setup('epub', 'paginated').bridge.canAutoScroll.value).toBe(false)
  })
})
