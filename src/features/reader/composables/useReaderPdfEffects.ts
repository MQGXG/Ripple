import { watch, type Ref } from 'vue'
import type { PdfHighlightOverlay, PdfReaderAdapter } from '../services/pdfReader'
import type { ReaderPreferences } from '../services/readerPreferences'

type ReaderMode = 'epub' | 'text' | 'pdf' | null

interface ReaderPdfEffectsOptions {
  pdfHighlightOverlays: Ref<PdfHighlightOverlay[]>
  preferences: Ref<ReaderPreferences>
  mode: Ref<ReaderMode>
  getPdfAdapter: () => PdfReaderAdapter
}

/**
 * PDF 渲染副作用：高亮叠加层与缩放同步。集中放置，避免页面散落 watch。
 */
export function useReaderPdfEffects(options: ReaderPdfEffectsOptions) {
  const { pdfHighlightOverlays, preferences, mode, getPdfAdapter } = options

  watch(
    pdfHighlightOverlays,
    (items) => {
      getPdfAdapter().setHighlights(items)
    },
    { deep: true },
  )

  watch(
    () => preferences.value.pdfZoom,
    (zoom) => {
      if (mode.value === 'pdf') {
        getPdfAdapter().setZoom(zoom)
      }
    },
  )
}
