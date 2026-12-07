import { describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { defaultReaderPreferences } from '@/features/reader/services/readerPreferences'
import { useReaderCommands } from '@/features/reader/composables/useReaderCommands'

function setup(overrides: Record<string, unknown> = {}) {
  const actions = {
    nextPage: vi.fn(),
    prevPage: vi.fn(),
    toggleSidebar: vi.fn(),
    toggleReaderSettings: vi.fn(),
    toggleSearch: vi.fn(),
    toggleReadingRuler: vi.fn(),
    toggleFullscreen: vi.fn(),
    zoomPdf: vi.fn(),
    updatePreferences: vi.fn(),
    rotatePdf: vi.fn(),
    openPdfInfo: vi.fn(),
    openTermHighlights: vi.fn(),
    toggleChromePin: vi.fn(),
    exitRsvp: vi.fn(),
    startRsvp: vi.fn(),
    toggleParagraphMode: vi.fn(),
    exitParagraphMode: vi.fn(),
    startAutoScroll: vi.fn(),
    toggleAutoScroll: vi.fn(),
    openChapterRules: vi.fn(),
    toggleCompanionAlwaysOnTop: vi.fn(),
    toggleCompanionSkipTaskbar: vi.fn(),
    toggleCompanionDimOnLeave: vi.fn(),
    openCompanion: vi.fn(),
    openDetachedWindow: vi.fn(),
    dockToMainWindow: vi.fn(),
    closeTopLayer: vi.fn(),
  }

  const state = {
    readerSettingsOpen: ref(false),
    chapterRulesOpen: ref(false),
    moreMenuOpen: ref(false),
    pdfInfoOpen: ref(false),
    termHighlightsOpen: ref(false),
    selection: ref(null),
    mode: ref<'epub' | 'text' | 'pdf' | null>('text'),
    preferences: ref({ ...defaultReaderPreferences }),
    companion: false,
    detached: false,
    rsvpActive: ref(false),
    paragraphMode: ref(false),
    autoScrollActive: ref(false),
    autoScrollPaused: ref(false),
    canAutoScroll: ref(true),
    companionAlwaysOnTop: ref(true),
    companionSkipTaskbar: ref(true),
    companionDimOnLeave: ref(true),
    ...overrides,
  }

  const bridge = useReaderCommands({ state, actions })

  return { actions, state, bridge }
}

function command(bridge: ReturnType<typeof setup>['bridge'], id: string) {
  return bridge.commands.value.find((item) => item.id === id)!
}

describe('useReaderCommands', () => {
  it('builds the full command list', () => {
    const { bridge } = setup()

    expect(bridge.commands.value).toHaveLength(26)
    expect(bridge.commands.value.map((item) => item.id)).toContain('reader.escape')
  })

  it('blocks paging while panels or a selection are open', () => {
    const { bridge, state } = setup()

    expect(command(bridge, 'reader.nextPage').when?.()).toBe(true)

    state.readerSettingsOpen.value = true
    expect(command(bridge, 'reader.nextPage').when?.()).toBe(false)

    state.readerSettingsOpen.value = false
    state.selection.value = { text: 'x' } as never
    expect(command(bridge, 'reader.prevPage').when?.()).toBe(false)
  })

  it('reflects reader preferences in labels', () => {
    const { bridge, state } = setup()

    state.preferences.value.readingRuler = true
    expect(command(bridge, 'reader.toggleRuler').label).toBe('关闭阅读尺')

    state.preferences.value.readerFlow = 'scrolled'
    expect(command(bridge, 'reader.toggleFlow').label).toBe('翻页阅读')
  })

  it('delegates commands to actions', () => {
    const { bridge, actions, state } = setup()

    command(bridge, 'reader.nextPage').run()
    expect(actions.nextPage).toHaveBeenCalledOnce()

    state.rsvpActive.value = true
    command(bridge, 'reader.rsvp').run()
    expect(actions.exitRsvp).toHaveBeenCalled()

    state.rsvpActive.value = false
    command(bridge, 'reader.rsvp').run()
    expect(actions.startRsvp).toHaveBeenCalled()
  })

  it('lets Escape run inside editable targets', () => {
    const { bridge } = setup()

    expect(command(bridge, 'reader.escape').allowInEditable).toBe(true)
  })
})
