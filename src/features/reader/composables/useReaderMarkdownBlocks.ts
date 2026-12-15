import { computed } from 'vue'
import { parseMarkdownBlocks } from '../services/markdownReader'
import { renderMarkdownBlocks } from '../services/markdownSegments'
import type { MarkdownHighlightRange } from '../services/markdownSegments'

interface ReaderMarkdownBlocksOptions {
  currentTextChapter: { readonly value: string }
  currentTextHighlights: { readonly value: MarkdownHighlightRange[] }
  textSearchRange: { readonly value: { start: number; end: number } | null }
  enabled: { readonly value: boolean }
}

/**
 * Markdown 阅读面：章节原文先解析成块，再按高亮 / 搜索切分成渲染片段。
 * 解析结果与高亮分开缓存，切换高亮时不需要重新解析整章。
 */
export function useReaderMarkdownBlocks(options: ReaderMarkdownBlocksOptions) {
  const { currentTextChapter, currentTextHighlights, textSearchRange, enabled } = options

  const parsedBlocks = computed(() => {
    if (!enabled.value) return []

    const source = currentTextChapter.value

    if (!source.trim()) return []

    return parseMarkdownBlocks(source)
  })

  const markdownBlocks = computed(() => {
    if (!enabled.value) return []

    return renderMarkdownBlocks(
      parsedBlocks.value,
      currentTextHighlights.value,
      textSearchRange.value,
    )
  })

  return { markdownBlocks }
}
