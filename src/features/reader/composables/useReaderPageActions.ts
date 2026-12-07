import { readerPreferenceLimits } from '../services/readerPreferences'
import type { ReaderPreferences } from '../services/readerPreferences'

interface ReaderPageActionsOptions {
  preferences: { readonly value: ReaderPreferences }
  pdfPage: { readonly value: number }
  pdfPageCount: { readonly value: number }
  pdfPageInput: { value: string }
  updatePreferences: (patch: Partial<ReaderPreferences>) => void
  goToPdfPage: (page: number) => Promise<void>
  companion: boolean
  companionDimOnLeave: { readonly value: boolean }
  companionDimmed: { value: boolean }
  markPointerActive: () => void
  resetCursorIdle: () => void
}

/**
 * 阅读器页面级动作：PDF 缩放/旋转/页码、阅读尺开关与伴读窗指针状态。
 */
export function useReaderPageActions(options: ReaderPageActionsOptions) {
  const {
    preferences,
    pdfPage,
    pdfPageCount,
    pdfPageInput,
    updatePreferences,
    goToPdfPage,
    companion,
    companionDimOnLeave,
    companionDimmed,
    markPointerActive,
    resetCursorIdle,
  } = options

  function zoomPdf(direction: number): void {
    const step = readerPreferenceLimits.pdfZoom.step
    const next = preferences.value.pdfZoom + direction * step

    updatePreferences({ pdfZoom: next })
  }

  function rotatePdf(): void {
    updatePreferences({ pdfRotation: preferences.value.pdfRotation + 90 })
  }

  function commitPdfPage(): void {
    const parsed = Number.parseInt(pdfPageInput.value, 10)

    if (!Number.isFinite(parsed)) {
      pdfPageInput.value = String(pdfPage.value)
      return
    }

    const target = Math.min(Math.max(1, parsed), Math.max(1, pdfPageCount.value))
    pdfPageInput.value = String(target)
    void goToPdfPage(target).catch(() => {})
  }

  function toggleReadingRuler(): void {
    updatePreferences({ readingRuler: !preferences.value.readingRuler })
  }

  function onPointerMove(): void {
    markPointerActive()
  }

  function onPointerLeave(): void {
    resetCursorIdle()

    if (companion && companionDimOnLeave.value) companionDimmed.value = true
  }

  function onPointerEnter(): void {
    if (companion) companionDimmed.value = false
  }

  return {
    zoomPdf,
    rotatePdf,
    commitPdfPage,
    toggleReadingRuler,
    handleReaderPointerMove: onPointerMove,
    handleReaderPointerLeave: onPointerLeave,
    handleReaderPointerEnter: onPointerEnter,
  }
}
