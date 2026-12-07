import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { defaultReaderPreferences } from '@/features/reader/services/readerPreferences'
import type { TextChapter } from '@/features/reader/services/textReader'
import { useReaderRsvp } from '@/features/reader/composables/useReaderRsvp'

function setup(mode: 'epub' | 'text' | 'pdf' = 'text') {
  const applyLocator = vi.fn(async () => {})
  const showNotice = vi.fn()
  const stopAutoScroll = vi.fn()
  const exitParagraphMode = vi.fn()
  const textChapters = ref<TextChapter[]>([
    { title: '第一章', content: '一 二 三 四' },
    { title: '第二章', content: '五 六' },
  ])
  const textChapterIndex = ref(0)

  return {
    applyLocator,
    showNotice,
    stopAutoScroll,
    exitParagraphMode,
    textChapters,
    bridge: useReaderRsvp({
      mode: ref<'epub' | 'text' | 'pdf' | null>(mode),
      textChapters,
      textChapterIndex,
      currentTextChapter: () => textChapters.value[textChapterIndex.value]?.content ?? '',
      currentTextOffset: () => 0,
      applyLocator,
      preferences: ref({ ...defaultReaderPreferences, rsvpWpm: 300 }),
      updatePreferences: vi.fn(),
      autoScrollActive: ref(false),
      stopAutoScroll,
      isParagraphMode: () => false,
      exitParagraphMode,
      engine: {
        sectionCount: () => 3,
        sectionItems: () => [
          { index: 0, label: '第一节' },
          { index: 1, label: '第二节' },
          { index: 2, label: '第三节' },
        ],
        currentSectionIndex: () => 1,
        sectionText: async () => '甲 乙 丙',
        sectionLabel: async (index) => `第 ${index + 1} 节`,
        cfiAtTextOffset: async () => 'epubcfi(x)',
        displayCfi: async () => {},
      },
      epubTocLabel: (index) => `目录 ${index}`,
      showNotice,
    }),
  }
}

describe('useReaderRsvp', () => {
  beforeEach(() => {
    vi.useFakeTimers()
  })

  afterEach(() => {
    vi.useRealTimers()
  })

  it('starts from the current text chapter and can pause and seek', async () => {
    const { bridge } = setup('text')

    await bridge.start()

    expect(bridge.active.value).toBe(true)
    expect(bridge.words.value.length).toBeGreaterThan(0)
    expect(bridge.label.value).toBe('第一章')

    bridge.togglePause()
    expect(bridge.paused.value).toBe(true)

    bridge.seek(2)
    expect(bridge.index.value).toBe(2)
    expect(bridge.currentWord.value).not.toBeNull()
  })

  it('advances and stops at the end of the last chapter', async () => {
    const { bridge, showNotice } = setup('text')
    await bridge.start()
    await bridge.selectChapter(1)
    bridge.seek(bridge.words.value.length - 1)

    bridge.advance(1)
    await Promise.resolve()

    expect(bridge.paused.value).toBe(true)
    expect(showNotice).toHaveBeenCalledWith('已到末尾')
  })

  it('exits without persisting when requested', async () => {
    const { bridge, applyLocator } = setup('text')
    await bridge.start()

    bridge.exit(false)

    expect(bridge.active.value).toBe(false)
    expect(bridge.words.value).toEqual([])
    expect(applyLocator).not.toHaveBeenCalled()
  })

  it('persists the text position when exiting', async () => {
    const { bridge, applyLocator } = setup('text')
    await bridge.start()
    const word = bridge.currentWord.value!

    bridge.exit()

    expect(applyLocator).toHaveBeenCalledWith({
      type: 'text',
      chapter: 0,
      offset: word.start,
    })
  })

  it('loads the current EPUB section and its chapter list', async () => {
    const { bridge } = setup('epub')

    await bridge.start()

    expect(bridge.active.value).toBe(true)
    expect(bridge.chapters.value).toEqual([
      { value: 0, label: '第一节' },
      { value: 1, label: '第二节' },
      { value: 2, label: '第三节' },
    ])
    expect(bridge.label.value).toBe('第 2 节')
  })

  it('rejects PDF mode with a notice', async () => {
    const { bridge, showNotice } = setup('pdf')

    await bridge.start()

    expect(bridge.active.value).toBe(false)
    expect(showNotice).toHaveBeenCalledWith('PDF 暂不支持快读')
  })

  it('switches text chapters and reloads words', async () => {
    const { bridge } = setup('text')
    await bridge.start()

    await bridge.selectChapter(1)

    expect(bridge.chapter.value).toBe(1)
    expect(bridge.label.value).toBe('第二章')
  })
})
