import { computed, nextTick, ref, watch } from 'vue'
import type { ReaderPreferences } from '../services/readerPreferences'
import type { TextChapter } from '../services/textReader'

type ReaderMode = 'epub' | 'text' | 'pdf' | null

interface ReaderRulerOptions {
  preferences: { readonly value: ReaderPreferences }
  mode: { readonly value: ReaderMode }
  pageRef: { readonly value: HTMLElement | null }
  textViewer: { readonly value: HTMLElement | null }
  pdfViewer: { readonly value: HTMLElement | null }
  chromeTopInset: { readonly value: number }
  chromeBottomInset: { readonly value: number }
  textChapters: { readonly value: TextChapter[] }
  textChapterIndex: { readonly value: number }
  setTextChapter: (index: number, offset: number) => Promise<void>
  pauseAutoScroll: () => void
  /** PDF 页底/页顶继续滚动时的自动衔接，由分页逻辑实现。 */
  onPdfWheelPaging?: (event: WheelEvent) => void
}

const RULER_WHEEL_PIXELS_PER_LINE = 120

/**
 * 阅读尺与滚轮导航：遮罩、吸附、按行推进以及文本/PDF 滚轮处理。
 */
export function useReaderRuler(options: ReaderRulerOptions) {
  const {
    preferences,
    mode,
    pageRef,
    textViewer,
    pdfViewer,
    chromeTopInset,
    chromeBottomInset,
    textChapters,
    textChapterIndex,
    setTextChapter,
    pauseAutoScroll,
    onPdfWheelPaging,
  } = options

  const rulerTop = ref(0)
  const rulerMaskVersion = ref(0)
  let rulerWheelAccumulator = 0
  let rulerWheelTarget: number | null = null
  let rulerWheelResetTimer: number | null = null
  let rulerSnapTimer: number | null = null
  let rulerChapterSwitchAt = 0
  let textWheelAccumulator = 0
  let textWheelResetTimer: number | null = null

  const rulerHeight = computed(() =>
    Math.max(
      18,
      preferences.value.fontSize *
        preferences.value.lineHeight *
        preferences.value.rulerFocusLines,
    ),
  )
  const rulerLineHeight = computed(() =>
    Math.max(1, preferences.value.fontSize * preferences.value.lineHeight),
  )

  /** 找聚焦带中心附近真实文本行盒，避免遮罩切在半行上。 */
  function nearestTextLineRect(): { top: number; bottom: number; height: number } | null {
    const viewer = textViewer.value
    const page = pageRef.value

    if (!viewer || !page) return null

    const pageRect = page.getBoundingClientRect()
    const viewerRect = viewer.getBoundingClientRect()
    const x = viewerRect.left + viewerRect.width / 2
    const y = pageRect.top + rulerTop.value + rulerHeight.value / 2
    const element = document.elementFromPoint(x, y)
    const paragraph = element?.closest?.('[data-text-start]')

    if (!(paragraph instanceof HTMLElement)) return null

    const range = document.createRange()
    range.selectNodeContents(paragraph)
    const rects = [...range.getClientRects()].filter(
      (rect) => rect.width > 1 && rect.height > 1,
    )

    if (rects.length === 0) return null

    const containing = rects.find((rect) => y >= rect.top && y <= rect.bottom)
    const rect =
      containing ??
      rects.reduce((best, item) =>
        Math.abs((item.top + item.bottom) / 2 - y) <
        Math.abs((best.top + best.bottom) / 2 - y)
          ? item
          : best,
      )

    return { top: rect.top, bottom: rect.bottom, height: rect.height }
  }

  const textRulerMaskStyle = computed<Record<string, string> | undefined>(() => {
    void rulerMaskVersion.value

    if (!preferences.value.readingRuler || mode.value !== 'text') return undefined

    const viewer = textViewer.value
    const page = pageRef.value

    if (!viewer || !page) return undefined

    const viewerRect = viewer.getBoundingClientRect()
    const pageRect = page.getBoundingClientRect()
    const height = Math.max(1, viewerRect.height)
    const offsetTop = viewerRect.top - pageRect.top
    const lineRect = nearestTextLineRect()
    const fixedTop = rulerTop.value - offsetTop
    const top = Math.min(
      height,
      Math.max(0, lineRect ? lineRect.top - viewerRect.top : fixedTop),
    )
    const clearHeight = lineRect
      ? Math.max(lineRect.height, rulerLineHeight.value) *
        Math.max(1, preferences.value.rulerFocusLines)
      : rulerHeight.value
    const bottom = Math.min(height, Math.max(top, top + clearHeight))
    const dim = Math.min(1, Math.max(0, preferences.value.rulerDimOpacity))
    const gradient = `linear-gradient(to bottom, rgba(0, 0, 0, ${dim}) 0px, rgba(0, 0, 0, ${dim}) ${top}px, rgba(0, 0, 0, 1) ${top}px, rgba(0, 0, 0, 1) ${bottom}px, rgba(0, 0, 0, ${dim}) ${bottom}px, rgba(0, 0, 0, ${dim}) 100%)`

    return {
      maskImage: gradient,
      WebkitMaskImage: gradient,
    }
  })

  function cancelRulerLineSnap() {
    if (rulerSnapTimer !== null) {
      window.clearTimeout(rulerSnapTimer)
      rulerSnapTimer = null
    }
  }

  /** 滚动停止后把最近的真实行盒吸附到聚焦带中心。 */
  function snapRulerToLine() {
    if (!preferences.value.readingRuler || mode.value !== 'text') return

    const viewer = textViewer.value
    const page = pageRef.value

    if (!viewer || !page) return

    const line = nearestTextLineRect()

    if (!line) return

    const pageRect = page.getBoundingClientRect()
    const bandCenter = pageRect.top + rulerTop.value + rulerHeight.value / 2
    const lineCenter = (line.top + line.bottom) / 2
    const delta = lineCenter - bandCenter

    if (Math.abs(delta) < 1) return

    const maxScroll = Math.max(0, viewer.scrollHeight - viewer.clientHeight)
    const target = Math.min(maxScroll, Math.max(0, viewer.scrollTop + delta))

    if (Math.abs(target - viewer.scrollTop) < 1) return

    viewer.scrollTop = target
    rulerMaskVersion.value += 1
  }

  function scheduleRulerLineSnap() {
    if (!preferences.value.readingRuler || mode.value !== 'text') return

    cancelRulerLineSnap()
    rulerSnapTimer = window.setTimeout(() => {
      rulerSnapTimer = null
      snapRulerToLine()
    }, 140)
  }

  function setRulerTop(value: number) {
    const element = pageRef.value

    if (!element) return

    const rect = element.getBoundingClientRect()
    const contentTop = chromeTopInset.value
    const contentBottom = rect.height - chromeBottomInset.value
    const height = rulerHeight.value
    const minTop = contentTop + 4
    const maxTop = Math.max(minTop, contentBottom - height - 4)

    rulerTop.value = Math.min(Math.max(value, minTop), maxTop)
  }

  function centerRuler() {
    const element = pageRef.value

    if (!element) return

    const rect = element.getBoundingClientRect()
    const contentTop = chromeTopInset.value
    const contentBottom = rect.height - chromeBottomInset.value

    setRulerTop(contentTop + (contentBottom - contentTop - rulerHeight.value) / 2)
    rulerMaskVersion.value += 1
  }

  function resetRulerWheelState() {
    rulerWheelAccumulator = 0
    rulerWheelTarget = null
    cancelRulerLineSnap()

    if (rulerWheelResetTimer !== null) {
      window.clearTimeout(rulerWheelResetTimer)
      rulerWheelResetTimer = null
    }
  }

  function scheduleRulerWheelReset() {
    if (rulerWheelResetTimer !== null) window.clearTimeout(rulerWheelResetTimer)

    rulerWheelResetTimer = window.setTimeout(() => {
      rulerWheelResetTimer = null
      rulerWheelAccumulator = 0
      rulerWheelTarget = null
      rulerMaskVersion.value += 1
    }, 220)
  }

  function resetTextWheelAccumulator() {
    textWheelAccumulator = 0

    if (textWheelResetTimer !== null) {
      window.clearTimeout(textWheelResetTimer)
      textWheelResetTimer = null
    }
  }

  function accumulateTextWheel(delta: number, direction: 1 | -1): boolean {
    textWheelAccumulator += delta

    if (textWheelAccumulator >= 120) {
      resetTextWheelAccumulator()

      if (direction > 0) void setTextChapter(textChapterIndex.value + 1, 0)
      else void setTextChapter(textChapterIndex.value - 1, Number.MAX_SAFE_INTEGER)

      return true
    }

    if (textWheelResetTimer !== null) window.clearTimeout(textWheelResetTimer)

    textWheelResetTimer = window.setTimeout(() => {
      textWheelResetTimer = null
      textWheelAccumulator = 0
    }, 400)

    return false
  }

  /** 阅读尺开启时，滚轮按整行推进正文，聚焦带保持居中。 */
  function handleRulerWheel(element: HTMLElement, event: WheelEvent): boolean {
    if (!preferences.value.readingRuler) return false

    if (Date.now() - rulerChapterSwitchAt < 600) {
      scheduleRulerWheelReset()
      return true
    }

    const lineHeight = rulerLineHeight.value
    let wheelDelta =
      event.deltaMode === 1
        ? event.deltaY * RULER_WHEEL_PIXELS_PER_LINE
        : event.deltaMode === 2
          ? event.deltaY * Math.max(1, element.clientHeight)
          : event.deltaY

    if (preferences.value.reverseWheel && !event.ctrlKey) wheelDelta = -wheelDelta

    if (
      (rulerWheelAccumulator > 0 && wheelDelta < 0) ||
      (rulerWheelAccumulator < 0 && wheelDelta > 0)
    ) {
      rulerWheelAccumulator = 0
    }

    let wheelLines = 0

    if (Math.abs(wheelDelta) >= RULER_WHEEL_PIXELS_PER_LINE * 0.5) {
      const steps = Math.round(Math.abs(wheelDelta) / RULER_WHEEL_PIXELS_PER_LINE)

      if (steps >= 1) {
        rulerWheelAccumulator = 0
        wheelLines = Math.sign(wheelDelta) * steps
      }
    } else {
      rulerWheelAccumulator += wheelDelta
      wheelLines = Math.trunc(rulerWheelAccumulator / RULER_WHEEL_PIXELS_PER_LINE)
      rulerWheelAccumulator -= wheelLines * RULER_WHEEL_PIXELS_PER_LINE
    }

    if (wheelLines === 0) {
      scheduleRulerWheelReset()
      return true
    }

    const maxScroll = Math.max(0, element.scrollHeight - element.clientHeight)
    // PDF 阅读尺已到页底/页顶，继续同向滚动交给自动翻页；文本仍按行推进。
    if (mode.value === 'pdf') {
      const atBottom = element.scrollTop >= maxScroll - 1
      const atTop = element.scrollTop <= 1

      if ((wheelLines > 0 && atBottom) || (wheelLines < 0 && atTop)) return false
    }

    const base = rulerWheelTarget ?? element.scrollTop
    const desired = base + wheelLines * lineHeight

    if (mode.value === 'text' && preferences.value.autoNextChapter) {
      if (desired > maxScroll + 1 && textChapterIndex.value < textChapters.value.length - 1) {
        const switched = accumulateTextWheel(desired - maxScroll, 1)

        rulerWheelTarget = maxScroll
        element.scrollTo({ top: maxScroll, behavior: 'smooth' })

        if (switched) {
          rulerChapterSwitchAt = Date.now()
          resetRulerWheelState()
        }

        scheduleRulerWheelReset()
        return true
      }

      if (desired < -1 && textChapterIndex.value > 0) {
        const switched = accumulateTextWheel(-desired, -1)

        rulerWheelTarget = 0
        element.scrollTo({ top: 0, behavior: 'smooth' })

        if (switched) {
          rulerChapterSwitchAt = Date.now()
          resetRulerWheelState()
        }

        scheduleRulerWheelReset()
        return true
      }

      resetTextWheelAccumulator()
    }

    const target = Math.min(maxScroll, Math.max(0, desired))

    rulerWheelTarget = target
    element.scrollTo({ top: target, behavior: 'smooth' })
    scheduleRulerWheelReset()
    return true
  }

  function handleReverseWheel(event: WheelEvent) {
    if (!preferences.value.reverseWheel || event.ctrlKey) return
    const target = event.currentTarget as HTMLElement | null

    if (!target) return

    event.preventDefault()
    target.scrollTop -= event.deltaY
  }

  function stepRulerByLines(element: HTMLElement | null, lines: number): boolean {
    if (!preferences.value.readingRuler || !element) return false

    const lineHeight = rulerLineHeight.value
    const maxScroll = Math.max(0, element.scrollHeight - element.clientHeight)

    // PDF 已到页底/页顶时不再吸附，交回真实翻页。
    if (mode.value === 'pdf') {
      const atBottom = element.scrollTop >= maxScroll - 1
      const atTop = element.scrollTop <= 1

      if ((lines > 0 && atBottom) || (lines < 0 && atTop)) return false
    }

    const base = rulerWheelTarget ?? element.scrollTop
    const desired = base + lines * lineHeight

    if (mode.value === 'text' && preferences.value.autoNextChapter) {
      if (desired > maxScroll + 1 && textChapterIndex.value < textChapters.value.length - 1) {
        void setTextChapter(textChapterIndex.value + 1, 0)
        return true
      }

      if (desired < -1 && textChapterIndex.value > 0) {
        void setTextChapter(textChapterIndex.value - 1, Number.MAX_SAFE_INTEGER)
        return true
      }
    }

    const target = Math.min(maxScroll, Math.max(0, desired))

    rulerWheelTarget = target
    element.scrollTo({ top: target, behavior: 'smooth' })
    scheduleRulerWheelReset()
    return true
  }

  function onTextViewerWheel(event: WheelEvent) {
    pauseAutoScroll()

    const rulerTarget = textViewer.value

    if (rulerTarget && handleRulerWheel(rulerTarget, event)) {
      event.preventDefault()
      return
    }

    handleReverseWheel(event)

    if (mode.value !== 'text' || !preferences.value.autoNextChapter) return

    const element = textViewer.value

    if (!element) return

    const atBottom = element.scrollTop + element.clientHeight >= element.scrollHeight - 4
    const atTop = element.scrollTop <= 4
    const delta = preferences.value.reverseWheel ? -event.deltaY : event.deltaY

    if (delta > 0 && atBottom && textChapterIndex.value < textChapters.value.length - 1) {
      accumulateTextWheel(delta, 1)
      return
    }

    if (delta < 0 && atTop && textChapterIndex.value > 0) {
      accumulateTextWheel(-delta, -1)
      return
    }
  }

  function onPdfViewerWheel(event: WheelEvent) {
    pauseAutoScroll()

    const rulerTarget = pdfViewer.value

    if (rulerTarget && handleRulerWheel(rulerTarget, event)) {
      event.preventDefault()
      return
    }

    handleReverseWheel(event)
    // 阅读尺未接管时，页底/页顶的继续滚动交给自动翻页。
    onPdfWheelPaging?.(event)
  }

  function clampRuler() {
    if (preferences.value.readingRuler) setRulerTop(rulerTop.value)

    rulerMaskVersion.value += 1
  }

  function refreshMask(): void {
    rulerMaskVersion.value += 1
  }

  watch(
    () => preferences.value.readingRuler,
    (enabled) => {
      resetRulerWheelState()
      rulerMaskVersion.value += 1

      if (enabled) void nextTick(centerRuler)
    },
  )

  watch([rulerHeight, () => preferences.value.rulerFocusLines], () => {
    if (preferences.value.readingRuler) setRulerTop(rulerTop.value)

    rulerMaskVersion.value += 1
  })

  return {
    rulerTop,
    rulerMaskVersion,
    rulerHeight,
    textRulerMaskStyle,
    setRulerTop,
    centerRuler,
    scheduleRulerLineSnap,
    resetRulerWheelState,
    resetTextWheel: resetTextWheelAccumulator,
    handleRulerWheel,
    stepRulerByLines,
    onTextViewerWheel,
    onPdfViewerWheel,
    clampRuler,
    refreshMask,
  }
}
