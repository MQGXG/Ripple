import { nextTick, ref, watch } from 'vue'
import { toIpcError } from '@/services/ipc/invoke'
import type { ReaderLocator, ReaderSearchMatch } from '../services/readerAdapter'
import type { TextChapter } from '../services/textReader'
import { findTextMatches, makeSnippet } from '../services/textSearch'

type ReaderMode = 'epub' | 'text' | 'pdf' | null

interface ReaderSearchOptions {
  mode: { readonly value: ReaderMode }
  textChapters: { readonly value: TextChapter[] }
  textViewer: { readonly value: HTMLElement | null }
  applyLocator: (locator: ReaderLocator) => Promise<void>
  epubSearch: (query: string) => Promise<ReaderSearchMatch[]>
  showEpubHighlight: (cfi: string) => void
  pdfSearch: (query: string) => Promise<ReaderSearchMatch[]>
  showPdfHighlight: (match: ReaderSearchMatch) => void
  clearSearchHighlights: () => void
}

const SEARCH_DEBOUNCE_MS = 250
const MAX_TEXT_MATCHES = 200

/**
 * 阅读器搜索：面板开关、文本/EPUB/PDF 查询、结果切换与高亮清理。
 * 引擎访问通过回调注入，composable 不直接依赖 adapter。
 */
export function useReaderSearch(options: ReaderSearchOptions) {
  const {
    mode,
    textChapters,
    textViewer,
    applyLocator,
    epubSearch,
    showEpubHighlight,
    pdfSearch,
    showPdfHighlight,
    clearSearchHighlights,
  } = options

  const open = ref(false)
  const query = ref('')
  const matches = ref<ReaderSearchMatch[]>([])
  const activeIndex = ref(0)
  const busy = ref(false)
  const error = ref<string | null>(null)

  let debounceTimer: number | null = null
  let searchToken = 0

  function searchTextBook(text: string): ReaderSearchMatch[] {
    const found: ReaderSearchMatch[] = []

    for (const [index, chapter] of textChapters.value.entries()) {
      const remaining = MAX_TEXT_MATCHES - found.length

      if (remaining <= 0) break

      for (const item of findTextMatches(chapter.content, text, remaining)) {
        found.push({
          id: `text-${index}-${item.offset}`,
          locator: {
            type: 'text',
            chapter: index,
            offset: item.offset,
            length: item.length,
          },
          snippet: makeSnippet(chapter.content, item.offset, item.length),
          label: chapter.title,
        })
      }
    }

    return found
  }

  function openPanel(): void {
    open.value = true
  }

  function closePanel(): void {
    open.value = false
    query.value = ''
    matches.value = []
    activeIndex.value = 0
    busy.value = false
    error.value = null
    searchToken += 1

    if (debounceTimer !== null) {
      window.clearTimeout(debounceTimer)
      debounceTimer = null
    }

    clearSearchHighlights()
  }

  async function select(index: number): Promise<void> {
    const match = matches.value[index]

    if (!match) return

    activeIndex.value = index
    await applyLocator(match.locator)

    if (match.locator.type === 'epub') {
      showEpubHighlight(match.locator.cfi)
    } else if (match.locator.type === 'pdf') {
      showPdfHighlight(match)
    } else {
      await nextTick()
      textViewer.value?.querySelector('[data-search-match]')?.scrollIntoView({
        block: 'center',
      })
    }
  }

  async function run(): Promise<void> {
    const text = query.value.trim()

    if (!open.value) return

    if (text.length < 2) {
      matches.value = []
      activeIndex.value = 0
      busy.value = false
      error.value = null
      return
    }

    const token = ++searchToken
    busy.value = true
    error.value = null

    try {
      let found: ReaderSearchMatch[] = []

      if (mode.value === 'text') {
        found = searchTextBook(text)
      } else if (mode.value === 'pdf') {
        found = await pdfSearch(text)
      } else if (mode.value === 'epub') {
        found = await epubSearch(text)
      }

      if (token !== searchToken) return

      matches.value = found
      activeIndex.value = 0

      if (found.length > 0) {
        void select(0)
      }
    } catch (cause) {
      if (token === searchToken) {
        matches.value = []
        error.value = toIpcError(cause).message
      }
    } finally {
      if (token === searchToken) {
        busy.value = false
      }
    }
  }

  function next(): void {
    const total = matches.value.length

    if (total === 0) return

    void select((activeIndex.value + 1) % total)
  }

  function previous(): void {
    const total = matches.value.length

    if (total === 0) return

    void select((activeIndex.value - 1 + total) % total)
  }

  watch(query, () => {
    if (!open.value) return

    if (debounceTimer !== null) {
      window.clearTimeout(debounceTimer)
    }

    debounceTimer = window.setTimeout(() => {
      debounceTimer = null
      void run()
    }, SEARCH_DEBOUNCE_MS)
  })

  return { open, query, matches, activeIndex, busy, error, openPanel, closePanel, run, select, next, previous }
}
