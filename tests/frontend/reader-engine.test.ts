import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { defaultReaderPreferences } from '@/features/reader/services/readerPreferences'
import type { ReaderTocItem } from '@/features/reader/services/readerAdapter'
import type { PdfMetadata } from '@/features/reader/services/pdfReader'

const epub = vi.hoisted(() => ({
  open: vi.fn(),
  setReaderStyle: vi.fn(),
  getToc: vi.fn(),
  onLocationChange: vi.fn(),
  onSelected: vi.fn(),
  destroy: vi.fn(),
}))

const pdf = vi.hoisted(() => ({
  open: vi.fn(),
  setZoom: vi.fn(),
  setRotation: vi.fn(),
  setHighlights: vi.fn(),
  getPageCount: vi.fn(),
  onLocationChange: vi.fn(),
  currentLocation: vi.fn(),
  getMetadata: vi.fn(),
  getOutline: vi.fn(),
  destroy: vi.fn(),
}))

const { assetUrl } = vi.hoisted(() => ({ assetUrl: vi.fn((path: string) => `asset://${path}`) }))

vi.mock('@/features/reader/services/readerAdapter', () => ({
  EpubReaderAdapter: class {
    constructor() {
      Object.assign(this, epub)
    }
  },
}))

vi.mock('@/features/reader/services/pdfReader', () => ({
  PdfReaderAdapter: class {
    constructor() {
      Object.assign(this, pdf)
    }
  },
}))

vi.mock('@/services/ipc/assets', () => ({ libraryAssetUrl: assetUrl }))

import { useReaderEngine } from '@/features/reader/composables/useReaderEngine'

function setup() {
  const mode = ref<'epub' | 'text' | 'pdf' | null>(null)
  const toc = ref<ReaderTocItem[]>([])
  const textSource = ref('')
  const textFormat = ref<'txt' | 'md'>('txt')
  const textChapterIndex = ref(0)
  const textPercent = ref(0)
  const pdfOutline = ref<ReaderTocItem[]>([])
  const pdfPageCount = ref(0)
  const pdfMetadata = ref<PdfMetadata | null>(null)
  const handleEpubLocation = vi.fn()
  const handlePdfLocation = vi.fn()
  const applyTextChapters = vi.fn()
  const updateTextProgress = vi.fn()
  const onEpubSelection = vi.fn()

  const engine = useReaderEngine({
    preferences: ref({ ...defaultReaderPreferences }),
    mode,
    viewer: ref(document.createElement('div')),
    pdfViewer: ref(document.createElement('div')),
    toc,
    textSource,
    textFormat,
    textChapterIndex,
    textPercent,
    pdfOutline,
    pdfPageCount,
    pdfMetadata,
    readerContentStyle: ref({} as never),
    applyTextChapters,
    updateTextProgress,
    handleEpubLocation,
    handlePdfLocation,
    pdfHighlightOverlays: () => [],
    onEpubSelection,
  })

  return {
    engine,
    mode,
    toc,
    textSource,
    textChapterIndex,
    pdfPageCount,
    pdfMetadata,
    applyTextChapters,
    updateTextProgress,
    handleEpubLocation,
    handlePdfLocation,
    onEpubSelection,
  }
}

describe('useReaderEngine', () => {
  beforeEach(() => {
    for (const fn of Object.values(epub)) fn.mockReset()
    for (const fn of Object.values(pdf)) fn.mockReset()

    epub.getToc.mockReturnValue([{ id: 'c1', label: '第一章', href: 'a.xhtml', level: 0 }])
    epub.onLocationChange.mockReturnValue(() => {})
    epub.onSelected.mockReturnValue(() => {})
    pdf.getPageCount.mockReturnValue(10)
    pdf.onLocationChange.mockReturnValue(() => {})
    pdf.currentLocation.mockReturnValue(null)
    pdf.getMetadata.mockResolvedValue(null)
    pdf.getOutline.mockResolvedValue([])
  })

  it('opens EPUB with the current flow and wires subscriptions', async () => {
    const { engine, mode, toc, applyTextChapters } = setup()

    await engine.openEpub('books/a.epub')

    expect(mode.value).toBe('epub')
    expect(epub.open).toHaveBeenCalledWith('asset://books/a.epub', expect.any(HTMLElement), {
      flow: 'paginated',
      spread: 'single',
    })
    expect(epub.setReaderStyle).toHaveBeenCalled()
    expect(toc.value).toHaveLength(1)
    expect(epub.onLocationChange).toHaveBeenCalled()
    expect(epub.onSelected).toHaveBeenCalled()
    expect(applyTextChapters).not.toHaveBeenCalled()
  })

  it('opens text, splits chapters and reports progress', async () => {
    const { engine, mode, textSource, textChapterIndex, applyTextChapters, updateTextProgress } =
      setup()
    vi.stubGlobal(
      'fetch',
      vi.fn(async () => ({ ok: true, text: async () => '正文' })),
    )

    await engine.openText('books/a.txt')

    expect(mode.value).toBe('text')
    expect(textSource.value).toBe('正文')
    expect(textChapterIndex.value).toBe(0)
    expect(applyTextChapters).toHaveBeenCalledOnce()
    expect(updateTextProgress).toHaveBeenCalledOnce()

    vi.unstubAllGlobals()
  })

  it('opens PDF and loads metadata and outline', async () => {
    const { engine, mode, pdfPageCount } = setup()

    await engine.openPdf('books/a.pdf')
    await Promise.resolve()

    expect(mode.value).toBe('pdf')
    expect(pdf.open).toHaveBeenCalled()
    expect(pdf.setZoom).toHaveBeenCalled()
    expect(pdf.setRotation).toHaveBeenCalled()
    expect(pdfPageCount.value).toBe(10)
    expect(pdf.getMetadata).toHaveBeenCalled()
    expect(pdf.getOutline).toHaveBeenCalled()
  })

  it('destroys subscriptions and adapters', () => {
    const unsubscribe = vi.fn()
    const unsubscribeSelection = vi.fn()
    epub.onLocationChange.mockReturnValue(unsubscribe)
    epub.onSelected.mockReturnValue(unsubscribeSelection)
    const { engine } = setup()

    engine.destroy()

    expect(epub.destroy).toHaveBeenCalled()
    expect(pdf.destroy).toHaveBeenCalled()
  })
})
