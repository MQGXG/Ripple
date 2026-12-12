import { computed, ref } from 'vue'
import { toIpcError } from '@/services/ipc/invoke'
import type { RsvpWord } from '../services/rsvp'
import {
  normalizeRsvpWpm,
  rsvpWordDuration,
  splitRsvpWords,
} from '../services/rsvp'
import type { ReaderLocator } from '../services/readerAdapter'
import type { ReaderPreferences } from '../services/readerPreferences'
import type { TextChapter } from '../services/textReader'
import type { ReaderNoticeFn } from './useReaderNotice'

type ReaderMode = 'epub' | 'text' | 'pdf' | null

interface RsvpEngine {
  sectionCount: () => number
  sectionItems: () => { index: number; label: string }[]
  currentSectionIndex: () => number
  sectionText: (index: number) => Promise<string | null>
  sectionLabel: (index: number) => Promise<string | null>
  cfiAtTextOffset: (section: number, start: number, length: number) => Promise<string | null>
  displayCfi: (cfi: string) => Promise<void>
}

interface ReaderRsvpOptions {
  mode: { readonly value: ReaderMode }
  textChapters: { readonly value: TextChapter[] }
  textChapterIndex: { readonly value: number }
  currentTextChapter: () => string
  currentTextOffset: () => number
  applyLocator: (locator: ReaderLocator) => Promise<void>
  preferences: { readonly value: ReaderPreferences }
  updatePreferences: (patch: Partial<ReaderPreferences>) => void
  autoScrollActive: { readonly value: boolean }
  stopAutoScroll: () => void
  isParagraphMode: () => boolean
  exitParagraphMode: () => void
  engine: RsvpEngine
  epubTocLabel: (sectionIndex: number) => string | undefined
  showNotice: ReaderNoticeFn
}

/**
 * 快读（RSVP）状态机：加载词流、定时推进、暂停/跳转、章节切换与退出定位。
 * 文本来源与引擎访问通过依赖注入，页面只负责接线。
 */
export function useReaderRsvp(options: ReaderRsvpOptions) {
  const {
    mode,
    textChapters,
    textChapterIndex,
    currentTextChapter,
    currentTextOffset,
    applyLocator,
    preferences,
    updatePreferences,
    autoScrollActive,
    stopAutoScroll,
    isParagraphMode,
    exitParagraphMode,
    engine,
    epubTocLabel,
    showNotice,
  } = options

  const active = ref(false)
  const paused = ref(false)
  const loading = ref(false)
  const words = ref<RsvpWord[]>([])
  const text = ref('')
  const index = ref(0)
  const section = ref(0)
  const epubChapters = ref<{ value: number; label: string }[]>([])
  const chapter = ref(0)
  const title = ref('')

  let timer: number | null = null

  const currentWord = computed(() => words.value[index.value] ?? null)
  const total = computed(() => words.value.length)
  const label = computed(() => {
    if (mode.value === 'text') return textChapters.value[chapter.value]?.title ?? '快读'

    if (mode.value === 'epub') {
      return title.value || epubTocLabel(section.value) || '快读'
    }

    return '快读'
  })
  const chapters = computed(() => {
    if (mode.value === 'epub') return epubChapters.value
    if (mode.value !== 'text') return []

    return textChapters.value.map((item, chapterIndex) => ({
      value: chapterIndex,
      label: item.title || `第 ${chapterIndex + 1} 章`,
    }))
  })

  function clearTimer(): void {
    if (timer !== null) {
      window.clearTimeout(timer)
      timer = null
    }
  }

  function loadWords(source: string, startOffset: number): void {
    text.value = source
    words.value = splitRsvpWords(source)

    const nextIndex = words.value.findIndex((word) => word.end > startOffset)
    index.value = nextIndex >= 0 ? nextIndex : 0
  }

  function scheduleNext(): void {
    clearTimer()

    if (!active.value || paused.value || loading.value) return

    const word = currentWord.value

    if (!word) return

    timer = window.setTimeout(() => {
      timer = null
      advance(1)
    }, rsvpWordDuration(word, preferences.value.rsvpWpm, preferences.value.rsvpPunctuationPause))
  }

  function advance(delta: number): void {
    if (!active.value) return

    const next = index.value + delta

    if (next >= words.value.length) {
      void loadNextSection()
      return
    }

    index.value = Math.max(0, next)
    scheduleNext()
  }

  function seek(nextIndex: number): void {
    if (!active.value) return

    index.value = Math.min(
      Math.max(0, words.value.length - 1),
      Math.max(0, Math.round(nextIndex)),
    )

    if (!paused.value) scheduleNext()
  }

  function setWpm(value: number): void {
    updatePreferences({ rsvpWpm: normalizeRsvpWpm(value) })

    if (!paused.value) scheduleNext()
  }

  function setFontSize(value: number): void {
    updatePreferences({ rsvpFontSize: value })
  }

  function setPunctuationPause(value: number): void {
    updatePreferences({ rsvpPunctuationPause: value })

    if (!paused.value) scheduleNext()
  }

  async function selectChapter(nextIndex: number): Promise<void> {
    if (!active.value) return

    if (mode.value === 'text') {
      if (nextIndex < 0 || nextIndex >= textChapters.value.length) return

      chapter.value = nextIndex
      loadWords(textChapters.value[nextIndex]?.content ?? '', 0)

      if (!paused.value) scheduleNext()
      return
    }

    if (mode.value !== 'epub' || nextIndex < 0 || nextIndex >= engine.sectionCount()) return

    section.value = nextIndex
    loading.value = true

    try {
      const sectionText = await engine.sectionText(nextIndex)

      if (!sectionText) {
        paused.value = true
        showNotice('当前章节没有可快读的文字')
        return
      }

      loadWords(sectionText, 0)
      title.value = (await engine.sectionLabel(nextIndex)) ?? ''

      if (!paused.value) scheduleNext()
    } catch (cause) {
      paused.value = true
      showNotice(toIpcError(cause).message, 'error')
    } finally {
      loading.value = false
    }
  }

  function togglePause(): void {
    if (!active.value) return

    paused.value = !paused.value

    if (paused.value) clearTimer()
    else scheduleNext()
  }

  async function start(): Promise<void> {
    if (active.value) return

    if (mode.value === 'pdf') {
      showNotice('PDF 暂不支持快读')
      return
    }

    if (autoScrollActive.value) stopAutoScroll()
    if (isParagraphMode()) exitParagraphMode()

    active.value = true
    paused.value = false
    loading.value = mode.value === 'epub'

    try {
      if (mode.value === 'text') {
        chapter.value = textChapterIndex.value
        title.value = ''

        loadWords(currentTextChapter(), currentTextOffset())
      } else if (mode.value === 'epub') {
        const current = engine.currentSectionIndex()
        section.value = current >= 0 ? current : 0
        epubChapters.value = engine.sectionItems().map((item) => ({
          value: item.index,
          label: item.label,
        }))

        const sectionText = await engine.sectionText(section.value)

        if (!sectionText) {
          exit(false)
          showNotice('当前章节没有可快读的文字')
          return
        }

        loadWords(sectionText, 0)
        title.value = (await engine.sectionLabel(section.value)) ?? ''
      }

      if (words.value.length === 0) {
        exit(false)
        showNotice('当前章节没有可快读的文字')
        return
      }

      scheduleNext()
    } catch (cause) {
      exit(false)
      showNotice(toIpcError(cause).message, 'error')
    } finally {
      loading.value = false
    }
  }

  async function loadNextSection(): Promise<void> {
    if (mode.value === 'text') {
      if (chapter.value >= textChapters.value.length - 1) {
        finish()
        return
      }

      chapter.value += 1
      loadWords(textChapters.value[chapter.value]?.content ?? '', 0)
      scheduleNext()
      return
    }

    if (mode.value === 'epub') {
      if (section.value + 1 >= engine.sectionCount()) {
        finish()
        return
      }

      section.value += 1
      loading.value = true

      try {
        const sectionText = await engine.sectionText(section.value)

        if (!sectionText) {
          finish()
          return
        }

        loadWords(sectionText, 0)
        title.value = (await engine.sectionLabel(section.value)) ?? ''
      } finally {
        loading.value = false
      }

      scheduleNext()
    }
  }

  function finish(): void {
    clearTimer()
    paused.value = true
    showNotice('已到末尾')
  }

  function exit(persistPosition = true): void {
    const word = currentWord.value
    const currentChapter = chapter.value
    const currentSection = section.value

    clearTimer()
    active.value = false
    paused.value = false
    loading.value = false
    words.value = []
    text.value = ''
    epubChapters.value = []
    index.value = 0
    title.value = ''

    if (!persistPosition || !word) return

    if (mode.value === 'text') {
      void applyLocator({ type: 'text', chapter: currentChapter, offset: word.start })
      return
    }

    if (mode.value === 'epub') {
      void (async () => {
        const cfi = await engine.cfiAtTextOffset(
          currentSection,
          word.start,
          Math.max(1, word.end - word.start),
        )

        if (cfi) await engine.displayCfi(cfi)
      })()
    }
  }

  return {
    active,
    paused,
    loading,
    words,
    text,
    index,
    section,
    epubChapters,
    chapter,
    title,
    currentWord,
    total,
    label,
    chapters,
    start,
    exit,
    finish,
    advance,
    seek,
    togglePause,
    selectChapter,
    setWpm,
    setFontSize,
    setPunctuationPause,
    clearTimer,
  }
}
