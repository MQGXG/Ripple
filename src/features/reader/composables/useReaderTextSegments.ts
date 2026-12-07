import { computed } from 'vue'
import type { TextParagraphRange } from '../services/textReader'
import { splitTextParagraphsWithRanges } from '../services/textReader'

interface TextSegment {
  text: string
  color: string | null
  search?: boolean
}

interface ReaderTextSegmentsOptions {
  currentTextChapter: { readonly value: string }
  currentTextHighlights: {
    readonly value: Array<{ start: number; end: number; color: string }>
  }
  textSearchRange: { readonly value: { start: number; end: number } | null }
}

/**
 * 把当前章节拆成段落，并按高亮/搜索边界切分文本片段。
 */
export function useReaderTextSegments(options: ReaderTextSegmentsOptions) {
  const { currentTextChapter, currentTextHighlights, textSearchRange } = options

  function buildSegments(
    paragraph: TextParagraphRange,
    highlights: Array<{ start: number; end: number; color: string }>,
    searchRange: { start: number; end: number } | null,
  ): TextSegment[] {
    const boundaries = new Set([paragraph.start, paragraph.end])

    for (const highlight of highlights) {
      const start = Math.max(paragraph.start, highlight.start)
      const end = Math.min(paragraph.end, highlight.end)

      if (start < end) {
        boundaries.add(start)
        boundaries.add(end)
      }
    }

    if (searchRange) {
      const start = Math.max(paragraph.start, searchRange.start)
      const end = Math.min(paragraph.end, searchRange.end)

      if (start < end) {
        boundaries.add(start)
        boundaries.add(end)
      }
    }

    const points = [...boundaries].sort((a, b) => a - b)
    const segments: TextSegment[] = []

    for (let index = 0; index < points.length - 1; index += 1) {
      const start = points[index]!
      const end = points[index + 1]!
      const text = currentTextChapter.value.slice(start, end)

      if (!text) continue

      const search = Boolean(searchRange && searchRange.start <= start && searchRange.end >= end)
      const color = search
        ? null
        : (highlights.find((highlight) => highlight.start <= start && highlight.end >= end)
            ?.color ?? null)

      segments.push({ text, color, search })
    }

    return segments
  }

  const textParagraphs = computed(() =>
    splitTextParagraphsWithRanges(currentTextChapter.value).map((paragraph) => ({
      ...paragraph,
      segments: buildSegments(paragraph, currentTextHighlights.value, textSearchRange.value),
    })),
  )

  return { textParagraphs }
}
