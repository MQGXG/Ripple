import { describe, expect, it, vi } from 'vitest'
import { mount } from '@vue/test-utils'
import ReaderViewport from '@/features/reader/components/ReaderViewport.vue'

function mountViewport(overrides: Record<string, unknown> = {}) {
  const setViewer = vi.fn()
  const setPdfViewer = vi.fn()
  const setTextViewer = vi.fn()
  const onTextScroll = vi.fn()
  const onTextWheel = vi.fn()
  const onPauseAutoScroll = vi.fn()
  const onCaptureTextSelection = vi.fn()
  const onPdfScroll = vi.fn()
  const onPdfWheel = vi.fn()
  const onCapturePdfSelection = vi.fn()

  const wrapper = mount(ReaderViewport, {
    props: {
      mode: 'text',
      hideScrollbar: false,
      backgroundActive: false,
      stickyChapterTitle: true,
      readingRuler: false,
      rulerDimStickyTitle: false,
      rulerDimOpacity: 0.2,
      rulerTransitionEnabled: true,
      pageWidth: 720,
      horizontalInset: 24,
      paragraphSpacing: 1.2,
      firstLineIndent: 2,
      chromeTopInset: 56,
      chapterTitle: '第一章',
      paragraphs: [{ start: 0, segments: [{ text: '正文', color: null }] }],
      markdown: false,
      markdownBlocks: [],
      textViewerStyle: { paddingTop: '16px' },
      textRulerMaskStyle: undefined,
      readerTextStyle: { fontSize: '18px' },
      pdfViewerStyle: { paddingTop: '16px' },
      highlightFill: () => 'transparent',
      setViewer,
      setPdfViewer,
      setTextViewer,
      onTextScroll,
      onTextWheel,
      onPauseAutoScroll,
      onCaptureTextSelection,
      onPdfScroll,
      onPdfWheel,
      onCapturePdfSelection,
      ...overrides,
    },
  })

  return {
    wrapper,
    setViewer,
    setPdfViewer,
    setTextViewer,
    onTextScroll,
    onTextWheel,
    onPauseAutoScroll,
    onCaptureTextSelection,
    onPdfScroll,
    onPdfWheel,
    onCapturePdfSelection,
  }
}

describe('ReaderViewport', () => {
  it('renders text content and binds the text viewer element', () => {
    const { wrapper, setTextViewer } = mountViewport()

    expect(wrapper.text()).toContain('第一章')
    expect(wrapper.text()).toContain('正文')
    expect(setTextViewer).toHaveBeenCalled()
    expect(setTextViewer.mock.calls[0]![0]).toBeInstanceOf(HTMLDivElement)
  })

  it('renders the EPUB container', () => {
    const { wrapper, setViewer } = mountViewport({ mode: 'epub' })

    expect(setViewer).toHaveBeenCalled()
    expect(wrapper.find('[data-text-viewer]').exists()).toBe(false)
  })

  it('renders the PDF container and forwards events', async () => {
    const { wrapper, setPdfViewer, onPdfScroll, onPdfWheel, onPauseAutoScroll } = mountViewport({
      mode: 'pdf',
    })
    const pdf = wrapper.find('.bg-pdf')

    expect(setPdfViewer).toHaveBeenCalled()
    expect(pdf.exists()).toBe(true)

    await pdf.trigger('scroll')
    await pdf.trigger('wheel')
    await pdf.trigger('pointerdown')

    expect(onPdfScroll).toHaveBeenCalled()
    expect(onPdfWheel).toHaveBeenCalled()
    expect(onPauseAutoScroll).toHaveBeenCalled()
  })

  it('forwards text viewer scroll and selection events', async () => {
    const { wrapper, onTextScroll, onCaptureTextSelection } = mountViewport()
    const text = wrapper.find('[data-text-viewer]')

    await text.trigger('scroll')
    await text.trigger('mouseup')

    expect(onTextScroll).toHaveBeenCalled()
    expect(onCaptureTextSelection).toHaveBeenCalled()
  })
})
