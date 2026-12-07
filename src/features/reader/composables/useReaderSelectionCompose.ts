import type { ReaderLocator, ReaderSelection } from '../services/readerAdapter'

interface ReaderSelectionComposeOptions {
  selection: { value: ReaderSelection | null }
  selectionLocator: (selection: ReaderSelection) => ReaderLocator | null
  excerptBusy: { readonly value: boolean }
  noteComposer: {
    open: boolean
    editingId: string | null
    quote: string
    content: string
    locatorJson: string
    rect: unknown
  }
  clearSelection: () => void
  createExcerpt: (text: string, locatorJson: string) => Promise<unknown>
}

/**
 * 从选区创建阅读笔记或摘录的页面动作。
 */
export function useReaderSelectionCompose(options: ReaderSelectionComposeOptions) {
  const {
    selection,
    selectionLocator,
    excerptBusy,
    noteComposer,
    clearSelection,
    createExcerpt,
  } = options

  function openReaderNoteComposer(): void {
    const selected = selection.value

    if (!selected) return

    const locator = selectionLocator(selected)

    if (!locator) return

    noteComposer.open = true
    noteComposer.editingId = null
    noteComposer.quote = selected.text.slice(0, 2_000)
    noteComposer.content = ''
    noteComposer.locatorJson = JSON.stringify(locator)
    noteComposer.rect = selected.rect
    clearSelection()
  }

  async function createExcerptFromSelection(): Promise<void> {
    const selected = selection.value

    if (!selected || excerptBusy.value) return

    const locator = selectionLocator(selected)

    if (!locator) return

    await createExcerpt(selected.text, JSON.stringify(locator))
  }

  return { openReaderNoteComposer, createExcerptFromSelection }
}
