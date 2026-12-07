import type { ContentColorSettings, TermHighlight } from '@/types/app'
import type { ReaderLocator, ReaderSearchMatch } from '../services/readerAdapter'

type ReaderMode = 'epub' | 'text' | 'pdf' | null

interface ReaderTermLocateOptions {
  mode: { readonly value: ReaderMode }
  textViewer: { readonly value: HTMLElement | null }
  contentColorSettings: { readonly value: ContentColorSettings }
  enableColoring: () => Promise<void>
  locateEpubTerm: (term: string) => void
  searchPdf: (term: string) => Promise<ReaderSearchMatch[]>
  applyLocator: (locator: ReaderLocator) => Promise<void>
  showPdfHighlight: (match: ReaderSearchMatch) => void
}

/**
 * 术语定位：文本内滚动、EPUB 适配器定位与 PDF 搜索高亮。
 */
export function useReaderTermLocate(options: ReaderTermLocateOptions) {
  const {
    mode,
    textViewer,
    contentColorSettings,
    enableColoring,
    locateEpubTerm,
    searchPdf,
    applyLocator,
    showPdfHighlight,
  } = options

  function locateInText(term: string): boolean {
    const root = textViewer.value

    if (!root) return false

    const needle = term.trim().toLowerCase()

    if (!needle) return false

    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT)
    let node = walker.nextNode()

    while (node) {
      const text = node.textContent ?? ''
      const index = text.toLowerCase().indexOf(needle)

      if (index >= 0) {
        const range = document.createRange()
        range.setStart(node, index)
        range.setEnd(node, index + needle.length)
        const selection = window.getSelection()
        selection?.removeAllRanges()
        selection?.addRange(range)
        const rect = range.getBoundingClientRect()
        const rootRect = root.getBoundingClientRect()
        root.scrollTop += rect.top - rootRect.top - root.clientHeight / 3
        return true
      }

      node = walker.nextNode()
    }

    return false
  }

  async function locate(group: TermHighlight): Promise<void> {
    const term = group.terms[0]

    if (!term) return

    if (!contentColorSettings.value.enabled) {
      await enableColoring()
    }

    if (mode.value === 'text') {
      locateInText(term)
      return
    }

    if (mode.value === 'epub') {
      locateEpubTerm(term)
      return
    }

    if (mode.value === 'pdf') {
      const matches = await searchPdf(term)
      const match = matches[0]

      if (!match) return

      await applyLocator(match.locator)
      showPdfHighlight(match)
    }
  }

  return { locate, locateInText }
}
