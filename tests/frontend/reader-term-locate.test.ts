import { describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import type { ContentColorSettings } from '@/types/app'
import { useReaderTermLocate } from '@/features/reader/composables/useReaderTermLocate'

function settings(enabled: boolean): ContentColorSettings {
  return {
    enabled,
    quote: true,
    bracket: true,
    punctuation: true,
    number: true,
    english: true,
    marker: true,
    quoteColor: '#000000',
    bracketColor: '#000000',
    punctuationColor: '#000000',
    numberColor: '#000000',
    englishColor: '#000000',
    markerColor: '#000000',
  }
}

function group(terms: string[]) {
  return {
    id: 'g1',
    bookId: null,
    color: 'cinnabar',
    terms,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
  }
}

function setup(mode: 'epub' | 'text' | 'pdf' = 'epub', enabled = false) {
  const enableColoring = vi.fn(async () => {})
  const locateEpubTerm = vi.fn()
  const searchPdf = vi.fn(async () => [
    {
      id: 'm1',
      locator: { type: 'pdf' as const, page: 2, start: 3, length: 2 },
      snippet: '观澜',
      label: '第 2 页',
    },
  ])
  const applyLocator = vi.fn(async () => {})
  const showPdfHighlight = vi.fn()

  return {
    enableColoring,
    locateEpubTerm,
    searchPdf,
    applyLocator,
    showPdfHighlight,
    bridge: useReaderTermLocate({
      mode: ref<'epub' | 'text' | 'pdf' | null>(mode),
      textViewer: ref(null),
      contentColorSettings: ref(settings(enabled)),
      enableColoring,
      locateEpubTerm,
      searchPdf,
      applyLocator,
      showPdfHighlight,
    }),
  }
}

describe('useReaderTermLocate', () => {
  it('ignores groups without terms', async () => {
    const { bridge, enableColoring, locateEpubTerm } = setup('epub')

    await bridge.locate(group([]))

    expect(enableColoring).not.toHaveBeenCalled()
    expect(locateEpubTerm).not.toHaveBeenCalled()
  })

  it('enables coloring and locates EPUB terms', async () => {
    const { bridge, enableColoring, locateEpubTerm } = setup('epub', false)

    await bridge.locate(group(['观澜']))

    expect(enableColoring).toHaveBeenCalledOnce()
    expect(locateEpubTerm).toHaveBeenCalledWith('观澜')
  })

  it('searches PDF terms and highlights the first match', async () => {
    const { bridge, searchPdf, applyLocator, showPdfHighlight } = setup('pdf', true)

    await bridge.locate(group(['观澜']))

    expect(searchPdf).toHaveBeenCalledWith('观澜')
    expect(applyLocator).toHaveBeenCalledWith({
      type: 'pdf',
      page: 2,
      start: 3,
      length: 2,
    })
    expect(showPdfHighlight).toHaveBeenCalledOnce()
  })

  it('does not search text when the viewer is missing', () => {
    const { bridge } = setup('text')

    expect(bridge.locateInText('观澜')).toBe(false)
  })
})
