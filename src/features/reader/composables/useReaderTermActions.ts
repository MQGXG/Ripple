import { applyContentColors } from '../services/termHighlights'
import type { TermHighlight, ContentColorSettings } from '@/types/app'

type ReaderMode = 'epub' | 'text' | 'pdf' | null

interface ReaderTermActionsOptions {
  mode: { readonly value: ReaderMode }
  textViewer: { readonly value: HTMLElement | null }
  termHighlights: { readonly value: TermHighlight[] }
  contentColorSettings: { readonly value: ContentColorSettings }
  selection: { readonly value: { text: string } | null }
  openPanel: () => void
  openFromSelection: (text: string) => void
  cancelSelection: () => void
  closeMoreMenu: () => void
  setPdfContentColors: (groups: TermHighlight[], settings: ContentColorSettings) => void
  setEpubContentColors: (groups: TermHighlight[], settings: ContentColorSettings) => void
}

/**
 * 术语上色的页面动作：应用配色、打开面板、从选区创建。
 */
export function useReaderTermActions(options: ReaderTermActionsOptions) {
  const {
    mode,
    textViewer,
    termHighlights,
    contentColorSettings,
    selection,
    openPanel,
    openFromSelection,
    cancelSelection,
    closeMoreMenu,
    setPdfContentColors,
    setEpubContentColors,
  } = options

  function applyColoring(): void {
    if (mode.value === 'text' && textViewer.value) {
      applyContentColors(textViewer.value, termHighlights.value, contentColorSettings.value)
      return
    }

    if (mode.value === 'pdf') {
      setPdfContentColors(termHighlights.value, contentColorSettings.value)
      return
    }

    if (mode.value === 'epub') {
      setEpubContentColors(termHighlights.value, contentColorSettings.value)
    }
  }

  function openPanelAction(): void {
    if (!mode.value) return

    closeMoreMenu()
    openPanel()
  }

  function openFromSelectionAction(): void {
    const text = selection.value?.text.trim()

    if (!text) return

    openFromSelection(text)
    cancelSelection()
  }

  return { applyColoring, openPanelAction, openFromSelectionAction }
}
