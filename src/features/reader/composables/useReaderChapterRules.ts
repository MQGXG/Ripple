import { nextTick, ref } from 'vue'
import {
  splitChaptersForFormat,
  useReaderChapterRules as useChapterRulesService,
} from '../services/chapterRules'
import type { TextChapter } from '../services/textReader'

interface ReaderChapterRulesOptions {
  textSource: { readonly value: string }
  textFormat: { readonly value: 'txt' | 'md' }
  textChapters: { value: TextChapter[] }
  textChapterIndex: { value: number }
  scrollText: () => void
  onApplied: () => void
}

/**
 * 章节规则在页面侧的接线：面板开关、按规则重新切章与滚动复位。
 * 规则存取仍在 services/chapterRules，这里只做页面胶水。
 */
export function useReaderChapterRules(options: ReaderChapterRulesOptions) {
  const { textSource, textFormat, textChapters, textChapterIndex, scrollText, onApplied } = options
  const { chapterRules } = useChapterRulesService()
  const chapterRulesOpen = ref(false)

  function applyTextChapters() {
    if (!textSource.value) return

    textChapters.value = splitChaptersForFormat(
      textSource.value,
      chapterRules.value,
      textFormat.value,
    )
    textChapterIndex.value = Math.min(
      Math.max(0, textChapterIndex.value),
      Math.max(0, textChapters.value.length - 1),
    )
    void nextTick(() => {
      scrollText()
      onApplied()
    })
  }

  return { chapterRules, chapterRulesOpen, applyTextChapters }
}
