import { afterEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { useReaderSelection } from '@/features/reader/composables/useReaderSelection'

function setup(mode: 'epub' | 'text' | 'pdf' = 'text') {
  const clearAdapterSelection = vi.fn()
  const bridge = useReaderSelection({
    mode: ref(mode),
    textChapterIndex: ref(2),
    pdfViewer: ref(null),
    pdfPage: () => 7,
    currentHref: () => 'Text/ch-1.xhtml',
    clearAdapterSelection,
  })

  return { bridge, clearAdapterSelection }
}

function paragraph(start: number, text: string): HTMLParagraphElement {
  const element = document.createElement('p')
  element.dataset.textStart = String(start)
  element.textContent = text
  document.body.append(element)

  return element
}

afterEach(() => {
  document.body.innerHTML = ''
  vi.restoreAllMocks()
})

describe('useReaderSelection', () => {
  it('prefers the explicit locator', () => {
    const { bridge } = setup()
    const locator = { type: 'text' as const, chapter: 1, offset: 3, length: 2 }

    expect(bridge.locatorOf({ text: 'x', locator })).toEqual(locator)
  })

  it('builds an epub locator from a cfi range', () => {
    const { bridge } = setup('epub')

    expect(bridge.locatorOf({ text: 'x', cfiRange: 'epubcfi(/6/2)' })).toEqual({
      type: 'epub',
      cfi: 'epubcfi(/6/2)',
      href: 'Text/ch-1.xhtml',
    })
  })

  it('clears the selection and adapter state', () => {
    const removeAllRanges = vi.fn()
    vi.spyOn(window, 'getSelection').mockReturnValue({
      removeAllRanges,
    } as unknown as Selection)
    const { bridge, clearAdapterSelection } = setup()
    bridge.selection.value = { text: 'x' }

    bridge.cancel()

    expect(bridge.selection.value).toBeNull()
    expect(clearAdapterSelection).toHaveBeenCalledOnce()
    expect(removeAllRanges).toHaveBeenCalledOnce()
  })

  it('captures a text selection with chapter and offsets', () => {
    const startParagraph = paragraph(0, '观澜阅读')
    const endParagraph = startParagraph
    const range = document.createRange()
    const textNode = startParagraph.firstChild!
    range.setStart(textNode, 0)
    range.setEnd(textNode, 2)
    Object.assign(range, {
      getBoundingClientRect: () => ({
        left: 1,
        top: 2,
        right: 3,
        bottom: 4,
        width: 2,
        height: 2,
        x: 1,
        y: 2,
        toJSON: () => ({}),
      }),
    })

    vi.spyOn(window, 'getSelection').mockReturnValue({
      rangeCount: 1,
      isCollapsed: false,
      getRangeAt: () => range,
      toString: () => '观澜',
      removeAllRanges: vi.fn(),
    } as unknown as Selection)

    const { bridge } = setup('text')
    bridge.captureTextSelection()

    expect(bridge.selection.value?.text).toBe('观澜')
    expect(bridge.selection.value?.locator).toEqual({
      type: 'text',
      chapter: 2,
      offset: 0,
      length: 2,
    })
    expect(endParagraph.dataset.textStart).toBe('0')
  })

  it('clears the selection when the browser selection is collapsed', () => {
    vi.spyOn(window, 'getSelection').mockReturnValue({
      rangeCount: 0,
      isCollapsed: true,
    } as unknown as Selection)
    const { bridge } = setup('text')
    bridge.selection.value = { text: '旧选区' }

    bridge.captureTextSelection()

    expect(bridge.selection.value).toBeNull()
  })
})
