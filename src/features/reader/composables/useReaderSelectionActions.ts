import type { ReaderSelection } from '../services/readerAdapter'
import { formatCitation, normalizeSelectedSearchQuery } from '../services/selectionActions'
import type { ReaderPreferences } from '../services/readerPreferences'
import type { ReaderLocator } from '../services/readerAdapter'
import type { ReaderNoticeFn } from './useReaderNotice'

interface ReaderSelectionActionsOptions {
  selection: { readonly value: ReaderSelection | null }
  preferences: { readonly value: ReaderPreferences }
  bookTitle: () => string
  locatorLabel: (locator: ReaderLocator | null) => string
  currentLabel: () => string
  locatorOf: (selection: ReaderSelection) => ReaderLocator | null
  cancelSelection: () => void
  showNotice: ReaderNoticeFn
  openSearch: () => void
  setSearchQuery: (query: string) => void
  runSearch: () => Promise<void>
}

/**
 * 选中文本后的复制、引用复制与搜索动作。
 */
export function useReaderSelectionActions(options: ReaderSelectionActionsOptions) {
  const {
    selection,
    preferences,
    bookTitle,
    locatorLabel,
    currentLabel,
    locatorOf,
    cancelSelection,
    showNotice,
    openSearch,
    setSearchQuery,
    runSearch,
  } = options

  function citation(selected: ReaderSelection): string {
    const title = bookTitle().trim() || '未知书籍'
    const locator = locatorOf(selected)
    const label = locator ? locatorLabel(locator) : currentLabel()
    return formatCitation(selected.text, title, label)
  }

  async function copySelection(): Promise<void> {
    const selected = selection.value

    if (!selected) return

    const withCitation = preferences.value.copyWithCitation
    const text = withCitation ? citation(selected) : selected.text

    try {
      await navigator.clipboard.writeText(text)
    } catch {
      // 剪贴板不可用时保留选区，不打断阅读。
      return
    }

    showNotice(withCitation ? '已复制引用' : '已复制', 'success')
    cancelSelection()
  }

  function searchSelection(): void {
    const selected = selection.value

    if (!selected) return

    const query = normalizeSelectedSearchQuery(selected.text)

    if (!query) return

    openSearch()
    setSearchQuery(query)
    void runSearch()
    cancelSelection()
  }

  async function copyCitation(): Promise<void> {
    const selected = selection.value

    if (!selected) return

    const text = citation(selected)

    try {
      await navigator.clipboard.writeText(text)
      showNotice('已复制引用', 'success')
    } catch {
      showNotice('复制失败', 'error')
      return
    }

    cancelSelection()
  }

  return { citation, copySelection, searchSelection, copyCitation }
}
