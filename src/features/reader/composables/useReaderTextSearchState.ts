import { computed } from 'vue'
import type { ReaderSearchMatch } from '../services/readerAdapter'
import { parseReaderLocator } from '../services/readerUtils'
import type { Highlight } from '@/types/app'

type ReaderMode = 'epub' | 'text' | 'pdf' | null

interface ReaderTextSearchStateOptions {
  mode: { readonly value: ReaderMode }
  highlights: { readonly value: Highlight[] }
  textChapterIndex: { readonly value: number }
  searchMatches: { readonly value: ReaderSearchMatch[] }
  searchActiveIndex: { readonly value: number }
}

/**
 * 当前章节的高亮区间与文本搜索命中区间。
 */
export function useReaderTextSearchState(options: ReaderTextSearchStateOptions) {
  const { mode, highlights, textChapterIndex, searchMatches, searchActiveIndex } = options

  const currentTextHighlights = computed(() => {
    return highlights.value.flatMap((highlight) => {
      const locator = parseReaderLocator(highlight.locatorJson)

      if (locator?.type !== 'text' || locator.chapter !== textChapterIndex.value) return []

      const length = locator.length ?? 0

      if (length <= 0) return []

      return {
        start: locator.offset,
        end: locator.offset + length,
        color: highlight.color ?? 'yellow',
      }
    })
  })

  const searchActiveMatch = computed(() => searchMatches.value[searchActiveIndex.value] ?? null)
  const textSearchRange = computed(() => {
    const match = searchActiveMatch.value

    if (mode.value !== 'text' || !match || !match.locator || match.locator.type !== 'text') {
      return null
    }

    if (match.locator.chapter !== textChapterIndex.value) return null

    return {
      start: match.locator.offset,
      end: match.locator.offset + (match.locator.length ?? 0),
    }
  })

  return { currentTextHighlights, searchActiveMatch, textSearchRange }
}
