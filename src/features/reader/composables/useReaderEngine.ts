import { nextTick } from 'vue'
import { libraryAssetUrl } from '@/services/ipc/assets'
import { EpubReaderAdapter } from '../services/readerAdapter'
import type {
  ReaderContentStyle,
  ReaderLocation,
  ReaderSelection,
  ReaderTocItem,
} from '../services/readerAdapter'
import { PdfReaderAdapter } from '../services/pdfReader'
import type { PdfHighlightOverlay, PdfMetadata } from '../services/pdfReader'
import type { ReaderPreferences } from '../services/readerPreferences'

type ReaderMode = 'epub' | 'text' | 'pdf' | null

interface ReaderEngineOptions {
  preferences: { readonly value: ReaderPreferences }
  mode: { value: ReaderMode }
  viewer: { readonly value: HTMLElement | null }
  pdfViewer: { readonly value: HTMLElement | null }
  toc: { value: ReaderTocItem[] }
  textSource: { value: string }
  textFormat: { value: 'txt' | 'md' }
  textChapterIndex: { value: number }
  textPercent: { value: number }
  pdfOutline: { value: ReaderTocItem[] }
  pdfPageCount: { value: number }
  pdfMetadata: { value: PdfMetadata | null }
  readerContentStyle: { readonly value: ReaderContentStyle }
  applyTextChapters: () => void
  updateTextProgress: () => void
  handleEpubLocation: (location: ReaderLocation) => void
  handlePdfLocation: (location: ReaderLocation) => void
  pdfHighlightOverlays: () => PdfHighlightOverlay[]
  onEpubSelection: (selection: ReaderSelection) => void
}

/**
 * 阅读引擎：持有 EPUB/PDF 适配器，按格式打开书籍并管理订阅与销毁。
 * 页面状态通过引用注入，适配器接口保持不变。
 */
export function useReaderEngine(options: ReaderEngineOptions) {
  const {
    preferences,
    mode,
    viewer,
    pdfViewer,
    toc,
    textSource,
    textFormat,
    textChapterIndex,
    textPercent,
    pdfOutline,
    pdfPageCount,
    pdfMetadata,
    readerContentStyle,
    applyTextChapters,
    updateTextProgress,
    handleEpubLocation,
    handlePdfLocation,
    pdfHighlightOverlays,
    onEpubSelection,
  } = options

  const adapter = new EpubReaderAdapter()
  const pdfAdapter = new PdfReaderAdapter()

  let unsubscribe: (() => void) | null = null
  let unsubscribeSelection: (() => void) | null = null

  function disposeSubscriptions(): void {
    unsubscribe?.()
    unsubscribeSelection?.()
    unsubscribe = null
    unsubscribeSelection = null
  }

  async function openEpub(relativePath: string): Promise<void> {
    mode.value = 'epub'
    await nextTick()

    if (!viewer.value) {
      throw new Error('阅读器尚未准备好')
    }

    await adapter.open(libraryAssetUrl(relativePath), viewer.value, {
      flow: preferences.value.readerFlow,
      spread: preferences.value.readerSpread,
    })
    adapter.setReaderStyle(readerContentStyle.value)
    toc.value = adapter.getToc()

    disposeSubscriptions()
    unsubscribe = adapter.onLocationChange(handleEpubLocation)
    unsubscribeSelection = adapter.onSelected(onEpubSelection)
  }

  async function openText(relativePath: string): Promise<void> {
    const response = await fetch(libraryAssetUrl(relativePath))

    if (!response.ok) {
      throw new Error('无法读取文本文件')
    }

    const text = await response.text()

    mode.value = 'text'
    textSource.value = text
    textFormat.value = relativePath.toLowerCase().endsWith('.md') ? 'md' : 'txt'
    applyTextChapters()
    textChapterIndex.value = 0
    textPercent.value = 0
    await nextTick()
    updateTextProgress()
  }

  async function openPdf(relativePath: string): Promise<void> {
    mode.value = 'pdf'
    pdfOutline.value = []
    await nextTick()

    if (!pdfViewer.value) {
      throw new Error('阅读器尚未准备好')
    }

    await pdfAdapter.open(libraryAssetUrl(relativePath), pdfViewer.value)
    pdfAdapter.setZoom(preferences.value.pdfZoom)
    pdfAdapter.setRotation(preferences.value.pdfRotation)
    pdfAdapter.setHighlights(pdfHighlightOverlays())
    pdfPageCount.value = pdfAdapter.getPageCount()

    disposeSubscriptions()
    unsubscribe = pdfAdapter.onLocationChange(handlePdfLocation)

    const initial = pdfAdapter.currentLocation()

    if (initial) {
      handlePdfLocation(initial)
    }

    void pdfAdapter
      .getMetadata()
      .then((metadata) => {
        if (mode.value === 'pdf') {
          pdfMetadata.value = metadata
        }
      })
      .catch(() => {
        // 元数据读取失败不影响正文阅读。
      })

    void pdfAdapter
      .getOutline()
      .then((items) => {
        if (mode.value === 'pdf') {
          pdfOutline.value = items
        }
      })
      .catch(() => {
        // 大纲解析失败不影响正文阅读。
      })
  }

  function destroy(): void {
    disposeSubscriptions()
    adapter.destroy()
    pdfAdapter.destroy()
  }

  return { adapter, pdfAdapter, openEpub, openText, openPdf, destroy }
}
