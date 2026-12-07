import { describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { useReaderParagraphMode } from '@/features/reader/composables/useReaderParagraphMode'
import type { TextParagraphRange } from '@/features/reader/services/textReader'

function paragraphs(count: number): TextParagraphRange[] {
  return Array.from({ length: count }, (_, index) => ({
    text: `段落${index}`,
    start: index * 10,
    end: index * 10 + 5,
  }))
}

function setup(mode: 'epub' | 'text' | 'pdf' = 'text', count = 3) {
  const showNotice = vi.fn()
  const setTextChapter = vi.fn(async () => {})
  const listParagraphs = vi.fn(async () => [
    { id: 'p1', text: '一段', cfi: 'epubcfi(1)' },
    { id: 'p2', text: '二段', cfi: 'epubcfi(2)' },
  ])
  const displayCfi = vi.fn(async () => {})

  return {
    showNotice,
    setTextChapter,
    listParagraphs,
    displayCfi,
    bridge: useReaderParagraphMode({
      mode: ref<'epub' | 'text' | 'pdf' | null>(mode),
      textViewer: ref(null),
      textChapters: ref([
        { title: '第一章', content: 'a' },
        { title: '第二章', content: 'b' },
      ]),
      textChapterIndex: ref(0),
      textParagraphs: ref(paragraphs(count)),
      engine: {
        listParagraphs,
        displayCfi,
        currentSectionIndex: () => 0,
        sectionCount: () => 2,
      },
      setTextChapter,
      showNotice,
      autoScrollActive: ref(false),
      stopAutoScroll: vi.fn(),
    }),
  }
}

describe('useReaderParagraphMode', () => {
  it('rejects PDF paragraph mode', async () => {
    const { bridge, showNotice } = setup('pdf')

    await bridge.toggle()

    expect(bridge.active.value).toBe(false)
    expect(showNotice).toHaveBeenCalledWith('PDF 暂不支持段落模式')
  })

  it('enters and exits text paragraph mode', async () => {
    const { bridge } = setup('text')

    await bridge.toggle()
    expect(bridge.active.value).toBe(true)

    bridge.exit()
    expect(bridge.active.value).toBe(false)
  })

  it('moves to the next paragraph inside the chapter', async () => {
    const { bridge } = setup('text', 3)
    await bridge.toggle()

    await bridge.next()

    expect(bridge.index.value).toBe(1)
  })

  it('switches to the next chapter after the last paragraph', async () => {
    const { bridge, setTextChapter } = setup('text', 1)
    await bridge.toggle()

    await bridge.next()

    expect(setTextChapter).toHaveBeenCalledWith(1, 0)
    expect(bridge.index.value).toBe(0)
  })

  it('reports the beginning when there is no previous paragraph', async () => {
    const { bridge, showNotice } = setup('text', 2)
    await bridge.toggle()

    await bridge.previous()

    expect(showNotice).toHaveBeenCalledWith('已到开头')
  })

  it('loads EPUB paragraphs and displays their cfi', async () => {
    const { bridge, listParagraphs, displayCfi } = setup('epub')

    await bridge.toggle()

    expect(listParagraphs).toHaveBeenCalledWith(0)
    expect(displayCfi).toHaveBeenCalledWith('epubcfi(1)')
    expect(bridge.items.value).toHaveLength(2)
  })
})
