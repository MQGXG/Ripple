import { describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { defaultReaderPreferences } from '@/features/reader/services/readerPreferences'
import { useReaderRuler } from '@/features/reader/composables/useReaderRuler'

function scroller(scrollHeight = 240, clientHeight = 100, scrollTop = 0): HTMLElement {
  const element = document.createElement('div')
  Object.defineProperty(element, 'scrollHeight', { value: scrollHeight })
  Object.defineProperty(element, 'clientHeight', { value: clientHeight })
  Object.defineProperty(element, 'scrollTop', { value: scrollTop, writable: true })
  element.scrollTo = vi.fn()

  return element
}

function setup(
  readingRuler = true,
  autoNextChapter = false,
  mode: 'epub' | 'text' | 'pdf' | null = 'text',
  onPdfWheelPaging?: (event: WheelEvent) => void,
) {
  const textViewer = scroller()
  const pdfViewer = scroller()
  const pageRef = document.createElement('div')
  const setTextChapter = vi.fn(async () => {})
  const pauseAutoScroll = vi.fn()

  const bridge = useReaderRuler({
    preferences: ref({
      ...defaultReaderPreferences,
      readingRuler,
      autoNextChapter,
      fontSize: 16,
      lineHeight: 1.5,
      reverseWheel: false,
    }),
    mode: ref(mode),
    pageRef: ref(pageRef),
    textViewer: ref(textViewer),
    pdfViewer: ref(pdfViewer),
    chromeTopInset: ref(56),
    chromeBottomInset: ref(44),
    textChapters: ref([
      { title: '第一章', content: 'a' },
      { title: '第二章', content: 'b' },
    ]),
    textChapterIndex: ref(0),
    setTextChapter,
    pauseAutoScroll,
    onPdfWheelPaging,
  })

  return { bridge, textViewer, pdfViewer, setTextChapter, pauseAutoScroll }
}

function wheelEvent(deltaY: number): WheelEvent {
  return {
    deltaY,
    deltaMode: 0,
    ctrlKey: false,
    preventDefault: vi.fn(),
  } as unknown as WheelEvent
}

describe('useReaderRuler', () => {
  it('ignores ruler steps when the ruler is disabled', () => {
    const { bridge, textViewer } = setup(false)

    expect(bridge.stepRulerByLines(textViewer, 2)).toBe(false)
    expect(textViewer.scrollTo).not.toHaveBeenCalled()
  })

  it('scrolls by whole lines when the ruler is enabled', () => {
    const { bridge, textViewer } = setup(true)

    expect(bridge.stepRulerByLines(textViewer, 2)).toBe(true)
    expect(textViewer.scrollTo).toHaveBeenCalledWith({ top: 48, behavior: 'smooth' })
  })

  it('switches chapters when stepping past the end', () => {
    const { bridge, textViewer, setTextChapter } = setup(true, true)

    expect(bridge.stepRulerByLines(textViewer, 10)).toBe(true)
    expect(setTextChapter).toHaveBeenCalledWith(1, 0)
  })

  it('routes text wheel input through the ruler and pauses auto scroll', () => {
    const { bridge, textViewer, pauseAutoScroll } = setup(true)
    const event = wheelEvent(120)

    bridge.onTextViewerWheel(event)

    expect(pauseAutoScroll).toHaveBeenCalledOnce()
    expect(event.preventDefault).toHaveBeenCalledOnce()
    expect(textViewer.scrollTo).toHaveBeenCalled()
  })

  it('returns no mask style when the ruler is disabled', () => {
    const { bridge } = setup(false)

    expect(bridge.textRulerMaskStyle.value).toBeUndefined()
  })

  it('PDF 页底继续滚动时把手势交给自动翻页', () => {
    const onPdfWheelPaging = vi.fn()
    const { bridge, pdfViewer } = setup(true, false, 'pdf', onPdfWheelPaging)
    pdfViewer.scrollTop = 140

    bridge.onPdfViewerWheel(wheelEvent(120))

    expect(onPdfWheelPaging).toHaveBeenCalledOnce()
  })

  it('PDF 页底按行推进失败时回到真实翻页', () => {
    const { bridge, pdfViewer } = setup(true, false, 'pdf')
    pdfViewer.scrollTop = 140

    expect(bridge.stepRulerByLines(pdfViewer, 2)).toBe(false)
  })
})
