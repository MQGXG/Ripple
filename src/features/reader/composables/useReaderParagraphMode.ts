import { nextTick, ref } from 'vue'
import type { ReaderParagraph } from '../services/readerAdapter'
import type { TextChapter, TextParagraphRange } from '../services/textReader'
import type { ReaderNoticeFn } from './useReaderNotice'

type ReaderMode = 'epub' | 'text' | 'pdf' | null

interface ParagraphEngine {
  listParagraphs: (sectionIndex: number) => Promise<ReaderParagraph[]>
  displayCfi: (cfi: string) => Promise<void>
  currentSectionIndex: () => number
  sectionCount: () => number
}

interface ReaderParagraphModeOptions {
  mode: { readonly value: ReaderMode }
  textViewer: { readonly value: HTMLElement | null }
  textChapters: { readonly value: TextChapter[] }
  textChapterIndex: { readonly value: number }
  textParagraphs: { readonly value: TextParagraphRange[] }
  engine: ParagraphEngine
  setTextChapter: (index: number, offset: number) => Promise<void>
  showNotice: ReaderNoticeFn
  autoScrollActive: { readonly value: boolean }
  stopAutoScroll: () => void
}

/**
 * 段落模式：文本段落聚焦、EPUB 段落加载与上下段导航。
 */
export function useReaderParagraphMode(options: ReaderParagraphModeOptions) {
  const {
    mode,
    textViewer,
    textChapters,
    textChapterIndex,
    textParagraphs,
    engine,
    setTextChapter,
    showNotice,
    autoScrollActive,
    stopAutoScroll,
  } = options

  const active = ref(false)
  const index = ref(0)
  const section = ref(0)
  const items = ref<ReaderParagraph[]>([])
  const loading = ref(false)

  function currentTextParagraphIndex(): number {
    const container = textViewer.value

    if (!container) return 0

    const elements = [...container.querySelectorAll<HTMLElement>('p[data-text-start]')]

    if (elements.length === 0) return 0

    const targetTop = container.getBoundingClientRect().top + container.clientHeight * 0.35
    let result = 0

    elements.forEach((element, elementIndex) => {
      if (element.getBoundingClientRect().top <= targetTop) result = elementIndex
    })

    return result
  }

  function focusTextParagraph(target: number): void {
    const paragraph = textParagraphs.value[target]

    if (!paragraph) return

    const element = textViewer.value?.querySelector<HTMLElement>(
      `p[data-text-start="${paragraph.start}"]`,
    )
    element?.scrollIntoView({ block: 'center', behavior: 'smooth' })
  }

  async function loadEpubParagraphs(sectionIndex: number, paragraphIndex: number): Promise<void> {
    if (mode.value !== 'epub') return

    loading.value = true

    try {
      section.value = sectionIndex
      items.value = await engine.listParagraphs(sectionIndex)

      const clamped = Math.min(
        Math.max(0, paragraphIndex),
        Math.max(0, items.value.length - 1),
      )
      index.value = clamped

      const item = items.value[clamped]

      if (item?.cfi) await engine.displayCfi(item.cfi)
    } finally {
      loading.value = false
    }
  }

  async function toggle(): Promise<void> {
    if (active.value) {
      exit()
      return
    }

    if (mode.value === 'pdf') {
      showNotice('PDF 暂不支持段落模式')
      return
    }

    if (autoScrollActive.value) stopAutoScroll()

    active.value = true

    if (mode.value === 'text') {
      section.value = textChapterIndex.value
      index.value = currentTextParagraphIndex()
      await nextTick()
      focusTextParagraph(index.value)
      return
    }

    if (mode.value === 'epub') {
      const current = engine.currentSectionIndex()
      await loadEpubParagraphs(current >= 0 ? current : 0, 0)
    }
  }

  function exit(): void {
    active.value = false
    loading.value = false
  }

  async function next(): Promise<void> {
    if (loading.value) return

    if (mode.value === 'text') {
      if (index.value + 1 < textParagraphs.value.length) {
        index.value += 1
        focusTextParagraph(index.value)
        return
      }

      if (textChapterIndex.value < textChapters.value.length - 1) {
        await setTextChapter(textChapterIndex.value + 1, 0)
        section.value = textChapterIndex.value
        index.value = 0
        await nextTick()
        focusTextParagraph(0)
        return
      }

      showNotice('已到末尾')
      return
    }

    if (mode.value === 'epub') {
      if (index.value + 1 < items.value.length) {
        index.value += 1
        const item = items.value[index.value]

        if (item?.cfi) await engine.displayCfi(item.cfi)
        return
      }

      if (section.value + 1 < engine.sectionCount()) {
        await loadEpubParagraphs(section.value + 1, 0)
        return
      }

      showNotice('已到末尾')
    }
  }

  async function previous(): Promise<void> {
    if (loading.value) return

    if (mode.value === 'text') {
      if (index.value > 0) {
        index.value -= 1
        focusTextParagraph(index.value)
        return
      }

      if (textChapterIndex.value > 0) {
        await setTextChapter(textChapterIndex.value - 1, 0)
        section.value = textChapterIndex.value
        index.value = Math.max(0, textParagraphs.value.length - 1)
        await nextTick()
        focusTextParagraph(index.value)
        return
      }

      showNotice('已到开头')
      return
    }

    if (mode.value === 'epub') {
      if (index.value > 0) {
        index.value -= 1
        const item = items.value[index.value]

        if (item?.cfi) await engine.displayCfi(item.cfi)
        return
      }

      if (section.value > 0) {
        await loadEpubParagraphs(section.value - 1, Number.MAX_SAFE_INTEGER)
        return
      }

      showNotice('已到开头')
    }
  }

  return {
    active,
    index,
    section,
    items,
    loading,
    toggle,
    exit,
    next,
    previous,
  }
}
