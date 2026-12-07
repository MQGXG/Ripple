import { computed } from 'vue'
import { useAutoScroll } from '../services/autoScroll'
import type { ReaderPreferences } from '../services/readerPreferences'
import type { TextChapter } from '../services/textReader'

type ReaderMode = 'epub' | 'text' | 'pdf' | null

interface ReaderAutoScrollOptions {
  mode: { readonly value: ReaderMode }
  preferences: { readonly value: ReaderPreferences }
  textViewer: { readonly value: HTMLElement | null }
  pdfViewer: { readonly value: HTMLElement | null }
  textChapters: { readonly value: TextChapter[] }
  textChapterIndex: { readonly value: number }
  setTextChapter: (index: number, offset: number) => Promise<void>
  updatePreferences: (patch: Partial<ReaderPreferences>) => void
  epubScrollElement: () => HTMLElement | null
}

/**
 * 阅读器自动滚动：目标元素、跨章推进与可用条件。
 * 通用定时逻辑仍在 services/autoScroll。
 */
export function useReaderAutoScroll(options: ReaderAutoScrollOptions) {
  const {
    mode,
    preferences,
    textViewer,
    pdfViewer,
    textChapters,
    textChapterIndex,
    setTextChapter,
    updatePreferences,
    epubScrollElement,
  } = options

  function target(): HTMLElement | null {
    if (mode.value === 'text') return textViewer.value
    if (mode.value === 'pdf') return pdfViewer.value
    if (mode.value === 'epub' && preferences.value.readerFlow === 'scrolled') {
      return epubScrollElement()
    }

    return null
  }

  async function advanceAfterScroll(): Promise<boolean> {
    if (mode.value === 'text') {
      if (textChapterIndex.value >= textChapters.value.length - 1) return false

      await setTextChapter(textChapterIndex.value + 1, 0)
      return true
    }

    if (mode.value === 'epub' && preferences.value.readerFlow === 'scrolled') {
      const element = epubScrollElement()
      const before = element?.scrollHeight ?? 0

      await new Promise((resolve) => window.setTimeout(resolve, 500))

      const next = epubScrollElement()
      return (next?.scrollHeight ?? 0) > before
    }

    return false
  }

  const {
    active,
    paused,
    speed,
    start,
    stop,
    pause,
    toggle,
    adjustSpeed,
  } = useAutoScroll({
    getElement: target,
    onReachEnd: advanceAfterScroll,
    initialSpeed: preferences.value.autoScrollSpeed,
    onSpeedChange: (speed) => updatePreferences({ autoScrollSpeed: speed }),
  })

  const canAutoScroll = computed(
    () =>
      mode.value === 'text' ||
      mode.value === 'pdf' ||
      (mode.value === 'epub' && preferences.value.readerFlow === 'scrolled'),
  )

  function pauseOnInteraction(): void {
    if (active.value) pause()
  }

  return {
    active,
    paused,
    speed,
    start,
    stop,
    pause,
    toggle,
    adjustSpeed,
    canAutoScroll,
    pauseOnInteraction,
    target,
    advanceAfterScroll,
  }
}
