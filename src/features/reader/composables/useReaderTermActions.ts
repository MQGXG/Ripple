import { applyContentColors } from '../services/termHighlights'
import type { TermHighlight, ContentColorSettings } from '@/types/app'

type ReaderMode = 'epub' | 'text' | 'pdf' | null
type ContentColorSetter = (
  groups: TermHighlight[],
  settings: ContentColorSettings,
  colorSource: Element | null,
) => void

interface ReaderTermActionsOptions {
  mode: { readonly value: ReaderMode }
  textViewer: { readonly value: HTMLElement | null }
  termHighlights: { readonly value: TermHighlight[] }
  contentColorSettings: { readonly value: ContentColorSettings }
  /** 阅读页根节点：术语色从它的局部语义 token 取，而不是 :root。 */
  colorSource: { readonly value: HTMLElement | null }
  selection: { readonly value: { text: string } | null }
  openPanel: () => void
  openFromSelection: (text: string) => void
  cancelSelection: () => void
  closeMoreMenu: () => void
  setPdfContentColors: ContentColorSetter
  setEpubContentColors: ContentColorSetter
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
    colorSource,
    selection,
    openPanel,
    openFromSelection,
    cancelSelection,
    closeMoreMenu,
    setPdfContentColors,
    setEpubContentColors,
  } = options

  function applyColoring(): void {
    const source = colorSource.value

    if (mode.value === 'text' && textViewer.value) {
      applyContentColors(textViewer.value, termHighlights.value, contentColorSettings.value, source)
      return
    }

    if (mode.value === 'pdf') {
      setPdfContentColors(termHighlights.value, contentColorSettings.value, source)
      return
    }

    if (mode.value === 'epub') {
      setEpubContentColors(termHighlights.value, contentColorSettings.value, source)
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
