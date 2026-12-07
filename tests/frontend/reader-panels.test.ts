import { describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { defaultReaderPreferences } from '@/features/reader/services/readerPreferences'
import { useReaderPanels } from '@/features/reader/composables/useReaderPanels'

function setup() {
  const actions = {
    openSearchPanel: vi.fn(),
    closeSearch: vi.fn(),
    revealChrome: vi.fn(),
    scheduleChromeHide: vi.fn(),
    exitRsvp: vi.fn(),
    exitParagraphMode: vi.fn(),
    stopAutoScroll: vi.fn(),
    cancelSelection: vi.fn(),
  }

  const state = {
    mode: ref<'epub' | 'text' | 'pdf' | null>('text'),
    chapterRulesOpen: ref(false),
    termHighlightsOpen: ref(false),
    searchOpen: ref(false),
    rsvpActive: ref(false),
    paragraphMode: ref(false),
    autoScrollActive: ref(false),
    selection: ref<unknown>(null),
    preferences: ref({ ...defaultReaderPreferences, chromePinned: false }),
  }

  const bridge = useReaderPanels({ ...state, ...actions })

  return { bridge, actions, state }
}

describe('useReaderPanels', () => {
  it('opens and toggles the sidebar', () => {
    const { bridge, actions } = setup()

    bridge.openSidebar('notes')
    expect(bridge.sidebarOpen.value).toBe(true)
    expect(bridge.sidebarTab.value).toBe('notes')
    expect(actions.revealChrome).toHaveBeenCalled()

    bridge.toggleSidebar('notes')
    expect(bridge.sidebarOpen.value).toBe(false)

    bridge.toggleSidebar('toc')
    expect(bridge.sidebarOpen.value).toBe(true)
    expect(bridge.sidebarTab.value).toBe('toc')
  })

  it('keeps settings and menu mutually exclusive with the sidebar', () => {
    const { bridge } = setup()

    bridge.openSidebar('toc')
    bridge.toggleReaderSettings()
    expect(bridge.readerSettingsOpen.value).toBe(true)
    expect(bridge.sidebarOpen.value).toBe(false)

    bridge.toggleMoreMenu()
    expect(bridge.moreMenuOpen.value).toBe(true)
  })

  it('opens PDF info only in PDF mode', () => {
    const { bridge, state } = setup()

    bridge.openPdfInfo()
    expect(bridge.pdfInfoOpen.value).toBe(false)

    state.mode.value = 'pdf'
    bridge.openPdfInfo()
    expect(bridge.pdfInfoOpen.value).toBe(true)
  })

  it('opens search and closes other panels', () => {
    const { bridge, actions, state } = setup()
    bridge.openSidebar('toc')
    bridge.toggleReaderSettings()

    bridge.openSearch()

    expect(actions.openSearchPanel).toHaveBeenCalledOnce()
    expect(bridge.sidebarOpen.value).toBe(false)
    expect(bridge.readerSettingsOpen.value).toBe(false)

    state.searchOpen.value = true
    bridge.toggleSearch()
    expect(actions.closeSearch).toHaveBeenCalledOnce()
  })

  it('closes the top layer in priority order', () => {
    const { bridge, actions, state } = setup()

    state.rsvpActive.value = true
    bridge.closeTopLayer()
    expect(actions.exitRsvp).toHaveBeenCalled()
    expect(bridge.pdfInfoOpen.value).toBe(false)

    state.rsvpActive.value = false
    state.termHighlightsOpen.value = true
    bridge.closeTopLayer()
    expect(state.termHighlightsOpen.value).toBe(false)

    bridge.toggleMoreMenu()
    bridge.closeTopLayer()
    expect(bridge.moreMenuOpen.value).toBe(false)

    state.selection.value = { text: 'x' }
    bridge.closeTopLayer()
    expect(actions.cancelSelection).toHaveBeenCalled()
    expect(actions.scheduleChromeHide).toHaveBeenCalledWith(200)
  })

  it('reports whether any panel is open', () => {
    const { bridge, state } = setup()

    expect(bridge.hasOpenPanel()).toBe(false)
    state.chapterRulesOpen.value = true
    expect(bridge.hasOpenPanel()).toBe(true)
  })
})
