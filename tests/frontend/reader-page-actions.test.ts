import { describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { defaultReaderPreferences } from '@/features/reader/services/readerPreferences'
import { useReaderPageActions } from '@/features/reader/composables/useReaderPageActions'

function setup() {
  const preferences = ref({ ...defaultReaderPreferences, pdfZoom: 1, pdfRotation: 0 })
  const updatePreferences = vi.fn((patch) => Object.assign(preferences.value, patch))
  const goToPdfPage = vi.fn(async () => {})
  const markPointerActive = vi.fn()
  const resetCursorIdle = vi.fn()
  const companionDimmed = ref(false)

  const bridge = useReaderPageActions({
    preferences,
    pdfPage: ref(2),
    pdfPageCount: ref(10),
    pdfPageInput: ref('2'),
    updatePreferences,
    goToPdfPage,
    companion: true,
    companionDimOnLeave: ref(true),
    companionDimmed,
    markPointerActive,
    resetCursorIdle,
  })

  return {
    bridge,
    preferences,
    updatePreferences,
    goToPdfPage,
    markPointerActive,
    resetCursorIdle,
    companionDimmed,
  }
}

describe('useReaderPageActions', () => {
  it('zooms and rotates the PDF', () => {
    const { bridge, preferences } = setup()

    bridge.zoomPdf(1)
    expect(preferences.value.pdfZoom).toBeGreaterThan(1)

    bridge.rotatePdf()
    expect(preferences.value.pdfRotation).toBe(90)
  })

  it('commits the PDF page input before navigating', () => {
    const { bridge, goToPdfPage } = setup()

    bridge.commitPdfPage()
    expect(goToPdfPage).toHaveBeenCalledWith(2)
  })

  it('toggles the reading ruler', () => {
    const { bridge, preferences } = setup()

    bridge.toggleReadingRuler()
    expect(preferences.value.readingRuler).toBe(!defaultReaderPreferences.readingRuler)
  })

  it('marks pointer activity and companion dim state', () => {
    const { bridge, markPointerActive, resetCursorIdle, companionDimmed } = setup()

    bridge.handleReaderPointerMove()
    expect(markPointerActive).toHaveBeenCalled()

    bridge.handleReaderPointerLeave()
    expect(resetCursorIdle).toHaveBeenCalled()
    expect(companionDimmed.value).toBe(true)

    bridge.handleReaderPointerEnter()
    expect(companionDimmed.value).toBe(false)
  })
})
