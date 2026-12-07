import { ref } from 'vue'
import type { ReaderSidebarTab } from '../components/readerSidebarTypes'
import type { ReaderPreferences } from '../services/readerPreferences'

type ReaderMode = 'epub' | 'text' | 'pdf' | null

interface ReaderPanelsOptions {
  mode: { readonly value: ReaderMode }
  chapterRulesOpen: { value: boolean }
  termHighlightsOpen: { value: boolean }
  searchOpen: { readonly value: boolean }
  rsvpActive: { readonly value: boolean }
  paragraphMode: { readonly value: boolean }
  autoScrollActive: { readonly value: boolean }
  selection: { readonly value: unknown }
  preferences: { readonly value: ReaderPreferences }
  openSearchPanel: () => void
  closeSearch: () => void
  revealChrome: (delay?: number) => void
  scheduleChromeHide: (delay?: number) => void
  exitRsvp: (persistPosition?: boolean) => void
  exitParagraphMode: () => void
  stopAutoScroll: () => void
  cancelSelection: () => void
}

/**
 * 阅读器侧栏与浮层开关。只管理“哪个面板打开”，不承载面板业务。
 */
export function useReaderPanels(options: ReaderPanelsOptions) {
  const sidebarOpen = ref(false)
  const sidebarTab = ref<ReaderSidebarTab>('toc')
  const readerSettingsOpen = ref(false)
  const moreMenuOpen = ref(false)
  const pdfInfoOpen = ref(false)

  function hasOpenPanel(): boolean {
    return (
      readerSettingsOpen.value ||
      sidebarOpen.value ||
      options.chapterRulesOpen.value ||
      moreMenuOpen.value ||
      pdfInfoOpen.value ||
      options.termHighlightsOpen.value ||
      options.searchOpen.value
    )
  }

  function openSidebar(tab: ReaderSidebarTab): void {
    sidebarTab.value = tab
    sidebarOpen.value = true
    readerSettingsOpen.value = false
    options.revealChrome()
  }

  function toggleSidebar(tab: ReaderSidebarTab = sidebarTab.value): void {
    if (sidebarOpen.value && sidebarTab.value === tab) {
      sidebarOpen.value = false
      return
    }

    openSidebar(tab)
  }

  function toggleReaderSettings(): void {
    readerSettingsOpen.value = !readerSettingsOpen.value

    if (readerSettingsOpen.value) {
      sidebarOpen.value = false
      moreMenuOpen.value = false
      options.revealChrome()
    }
  }

  function toggleMoreMenu(): void {
    moreMenuOpen.value = !moreMenuOpen.value

    if (moreMenuOpen.value) {
      options.revealChrome()
    }
  }

  function openPdfInfo(): void {
    if (options.mode.value !== 'pdf') return

    moreMenuOpen.value = false
    pdfInfoOpen.value = true
  }

  function openSearch(): void {
    options.openSearchPanel()
    sidebarOpen.value = false
    readerSettingsOpen.value = false
    moreMenuOpen.value = false
    options.revealChrome()
  }

  function toggleSearch(): void {
    if (options.searchOpen.value) {
      options.closeSearch()
    } else {
      openSearch()
    }
  }

  function locateCurrentChapter(): void {
    sidebarTab.value = 'toc'
  }

  function closeTopLayer(): void {
    if (options.rsvpActive.value) {
      options.exitRsvp()
      return
    }

    if (options.termHighlightsOpen.value) {
      options.termHighlightsOpen.value = false
    } else if (pdfInfoOpen.value) {
      pdfInfoOpen.value = false
    } else if (options.searchOpen.value) {
      options.closeSearch()
    } else if (moreMenuOpen.value) {
      moreMenuOpen.value = false
    } else if (options.chapterRulesOpen.value) {
      options.chapterRulesOpen.value = false
    } else if (readerSettingsOpen.value) {
      readerSettingsOpen.value = false
    } else if (sidebarOpen.value) {
      sidebarOpen.value = false
    } else if (options.selection.value) {
      options.cancelSelection()
    } else if (options.paragraphMode.value) {
      options.exitParagraphMode()
    } else if (options.autoScrollActive.value) {
      options.stopAutoScroll()
    }

    if (!options.preferences.value.chromePinned) {
      options.scheduleChromeHide(200)
    }
  }

  return {
    sidebarOpen,
    sidebarTab,
    readerSettingsOpen,
    moreMenuOpen,
    pdfInfoOpen,
    hasOpenPanel,
    openSidebar,
    toggleSidebar,
    toggleReaderSettings,
    toggleMoreMenu,
    openPdfInfo,
    openSearch,
    toggleSearch,
    closeTopLayer,
    locateCurrentChapter,
  }
}
