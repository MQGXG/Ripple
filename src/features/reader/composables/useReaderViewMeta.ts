import { computed } from 'vue'
import type { ReaderParagraph, ReaderTocItem } from '../services/readerAdapter'
import type { PdfHighlightOverlay } from '../services/pdfReader'
import type { ReaderPreferences } from '../services/readerPreferences'
import { findActivePdfTocId, parseReaderLocator } from '../services/readerUtils'
import type { TextChapter } from '../services/textReader'
import type { Highlight } from '@/types/app'

type ReaderMode = 'epub' | 'text' | 'pdf' | null

interface ReaderViewMetaOptions {
  mode: { readonly value: ReaderMode }
  textChapters: { readonly value: TextChapter[] }
  textChapterIndex: { readonly value: number }
  currentTextChapter: { readonly value: string }
  currentHref: { readonly value: string | null }
  toc: { readonly value: ReaderTocItem[] }
  pdfOutline: { readonly value: ReaderTocItem[] }
  pdfPage: { readonly value: number }
  pdfPageCount: { readonly value: number }
  preferences: { readonly value: ReaderPreferences }
  companion: boolean
  chromeVisible: { readonly value: boolean }
  highlights: { readonly value: Highlight[] }
  textParagraphs: { readonly value: Array<{ start: number; text: string }> }
  paragraphItems: { readonly value: ReaderParagraph[] }
  paragraphIndex: { readonly value: number }
  highlightFill: (color: string | null) => string
}

/**
 * 阅读器视图派生状态：段落列表、PDF 高亮、目录、标签与状态栏文案。
 */
export function useReaderViewMeta(options: ReaderViewMetaOptions) {
  const {
    mode,
    textChapters,
    textChapterIndex,
    currentTextChapter,
    currentHref,
    toc,
    pdfOutline,
    pdfPage,
    pdfPageCount,
    preferences,
    companion,
    chromeVisible,
    highlights,
    textParagraphs,
    paragraphItems,
    paragraphIndex,
    highlightFill,
  } = options

  const textReaderParagraphs = computed<ReaderParagraph[]>(() =>
    textParagraphs.value.map((paragraph, index) => ({
      id: `text-${textChapterIndex.value}-${index}-${paragraph.start}`,
      text: paragraph.text,
      start: paragraph.start,
    })),
  )
  const paragraphList = computed<ReaderParagraph[]>(() =>
    mode.value === 'text' ? textReaderParagraphs.value : paragraphItems.value,
  )
  const currentParagraph = computed(() => paragraphList.value[paragraphIndex.value] ?? null)
  const paragraphTotal = computed(() => paragraphList.value.length)
  const pdfHighlightOverlays = computed<PdfHighlightOverlay[]>(() =>
    highlights.value.flatMap((highlight) => {
      const locator = parseReaderLocator(highlight.locatorJson)

      if (locator?.type !== 'pdf' || locator.start === undefined || !locator.length) return []

      return [
        {
          page: locator.page,
          start: locator.start,
          length: locator.length,
          fill: highlightFill(highlight.color),
        },
      ]
    }),
  )
  const panelInsetStyle = computed(() => ({
    top: companion || chromeVisible.value ? `${companion ? 36 : 56}px` : '0px',
    bottom: companion || chromeVisible.value ? `${companion ? 34 : 44}px` : '0px',
  }))
  const textWordCount = computed(() => currentTextChapter.value.replace(/\s/g, '').length)
  const modeLabel = computed(() => {
    if (mode.value === 'pdf') return 'PDF'
    if (mode.value === 'text') return 'TXT / Markdown'
    return 'EPUB'
  })
  const pdfZoomLabel = computed(() => `${Math.round(preferences.value.pdfZoom * 100)}%`)
  const tocItems = computed<ReaderTocItem[]>(() => {
    if (mode.value === 'pdf') return pdfOutline.value
    if (mode.value !== 'text') return toc.value

    return textChapters.value.map((chapter, index) => ({
      id: `text-${index}`,
      label: chapter.title,
      href: '',
      level: 0,
    }))
  })
  const currentLabel = computed(() => {
    if (mode.value === 'pdf') {
      return pdfPageCount.value > 0 ? `第 ${pdfPage.value} / ${pdfPageCount.value} 页` : ''
    }

    if (mode.value === 'text') {
      return textChapters.value[textChapterIndex.value]?.title ?? ''
    }

    return currentHref.value?.split('/').pop() ?? ''
  })
  const activeTocId = computed<string | null>(() => {
    if (mode.value === 'text') return `text-${textChapterIndex.value}`
    if (mode.value === 'pdf') return findActivePdfTocId(pdfOutline.value, pdfPage.value)

    const href = currentHref.value

    if (!href) return null

    const target = href.split('#')[0]
    return (
      toc.value.find((item) => item.href === href || item.href.split('#')[0] === target)?.id ?? null
    )
  })

  return {
    textReaderParagraphs,
    paragraphList,
    currentParagraph,
    paragraphTotal,
    pdfHighlightOverlays,
    panelInsetStyle,
    textWordCount,
    modeLabel,
    pdfZoomLabel,
    tocItems,
    currentLabel,
    activeTocId,
  }
}
