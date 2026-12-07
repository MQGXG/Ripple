import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import type { ReaderSearchMatch } from '@/features/reader/services/readerAdapter'
import type { TextChapter } from '@/features/reader/services/textReader'
import { useReaderSearch } from '@/features/reader/composables/useReaderSearch'

function epubMatch(id: string): ReaderSearchMatch {
  return {
    id,
    locator: { type: 'epub', cfi: `epubcfi(${id})` },
    snippet: id,
    label: id,
  }
}

function setup(mode: 'epub' | 'text' | 'pdf' = 'epub') {
  const applyLocator = vi.fn(async () => {})
  const epubSearch = vi.fn(async () => [epubMatch('e1'), epubMatch('e2')])
  const pdfSearch = vi.fn(async () => [])
  const showEpubHighlight = vi.fn()
  const showPdfHighlight = vi.fn()
  const clearSearchHighlights = vi.fn()

  return {
    applyLocator,
    epubSearch,
    pdfSearch,
    showEpubHighlight,
    showPdfHighlight,
    clearSearchHighlights,
    bridge: useReaderSearch({
      mode: ref(mode),
      textChapters: ref<TextChapter[]>([{ title: '第一章', content: 'hello hello' }]),
      textViewer: ref(null),
      applyLocator,
      epubSearch,
      showEpubHighlight,
      pdfSearch,
      showPdfHighlight,
      clearSearchHighlights,
    }),
  }
}

describe('useReaderSearch', () => {
  beforeEach(() => {
    vi.useFakeTimers()
  })

  it('clears results for short queries', async () => {
    const { bridge } = setup()
    bridge.openPanel()
    bridge.query.value = 'a'

    await bridge.run()

    expect(bridge.matches.value).toEqual([])
    expect(bridge.busy.value).toBe(false)
  })

  it('searches EPUB content and highlights the first match', async () => {
    const { bridge, epubSearch, showEpubHighlight, applyLocator } = setup('epub')
    bridge.openPanel()
    bridge.query.value = '观澜'

    await bridge.run()

    expect(epubSearch).toHaveBeenCalledWith('观澜')
    expect(bridge.matches.value).toHaveLength(2)
    expect(bridge.activeIndex.value).toBe(0)
    await Promise.resolve()
    expect(applyLocator).toHaveBeenCalledWith({ type: 'epub', cfi: 'epubcfi(e1)' })
    expect(showEpubHighlight).toHaveBeenCalledWith('epubcfi(e1)')
  })

  it('searches text chapters locally', async () => {
    const { bridge, applyLocator } = setup('text')
    bridge.openPanel()
    bridge.query.value = 'hello'

    await bridge.run()

    expect(bridge.matches.value).toHaveLength(2)
    expect(bridge.matches.value[0]?.locator).toEqual({
      type: 'text',
      chapter: 0,
      offset: 0,
      length: 5,
    })
    expect(applyLocator).toHaveBeenCalled()
  })

  it('wraps next and previous navigation', async () => {
    const { bridge, applyLocator } = setup('epub')
    bridge.openPanel()
    bridge.query.value = '观澜'
    await bridge.run()
    applyLocator.mockClear()

    bridge.previous()
    await Promise.resolve()
    expect(bridge.activeIndex.value).toBe(1)

    bridge.next()
    await Promise.resolve()
    expect(bridge.activeIndex.value).toBe(0)
  })

  it('closes the panel, resets state and clears highlights', () => {
    const { bridge, clearSearchHighlights } = setup()
    bridge.openPanel()
    bridge.query.value = '观澜'
    bridge.matches.value = [epubMatch('e1')]

    bridge.closePanel()

    expect(bridge.open.value).toBe(false)
    expect(bridge.query.value).toBe('')
    expect(bridge.matches.value).toEqual([])
    expect(bridge.error.value).toBeNull()
    expect(clearSearchHighlights).toHaveBeenCalledOnce()
  })

  it('debounces query changes while the panel is open', async () => {
    const { bridge, epubSearch } = setup('epub')
    bridge.openPanel()
    bridge.query.value = '观澜'

    await vi.advanceTimersByTimeAsync(249)
    expect(epubSearch).not.toHaveBeenCalled()

    await vi.advanceTimersByTimeAsync(1)
    expect(epubSearch).toHaveBeenCalledWith('观澜')
  })
})
