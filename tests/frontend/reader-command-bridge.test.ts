import { describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import type { ReaderCommand } from '@/features/reader/services/readerCommands'

vi.mock('@/features/reader/services/readerCommands', async (importOriginal) => {
  const actual = await importOriginal<typeof import('@/features/reader/services/readerCommands')>()

  return { ...actual, useReaderCommandHandler: vi.fn() }
})

import { useReaderCommandBridge } from '@/features/reader/composables/useReaderCommandBridge'

const IDS = [
  'reader.toggleSidebar',
  'reader.toggleSettings',
  'reader.search',
  'reader.toggleRuler',
  'reader.openChapterRules',
  'reader.pdfZoomIn',
  'reader.pdfZoomOut',
  'reader.pdfZoomReset',
  'reader.pdfRotate',
  'reader.pdfInfo',
  'reader.termHighlights',
  'reader.rsvp',
  'reader.paragraphMode',
  'reader.autoScroll',
  'reader.toggleFlow',
  'reader.companionTop',
  'reader.companionTaskbar',
  'reader.companionDim',
  'reader.openCompanion',
  'reader.openWindow',
  'reader.dockWindow',
  'reader.toggleFullscreen',
  'reader.toggleChromePin',
]

function commands(): ReaderCommand[] {
  return IDS.map((id, index) => ({
    id,
    label: id,
    keys: id === 'reader.rsvp' ? ['Mod+F'] : index === 0 ? ['Mod+B'] : [],
    run: vi.fn(),
  }))
}

function createBridge(
  overrides: Partial<Parameters<typeof useReaderCommandBridge>[0]> = {},
) {
  return useReaderCommandBridge({
    commands: ref(commands()),
    companion: false,
    sidebarOpen: ref(true),
    searchOpen: ref(false),
    fullscreen: ref(false),
    closeMenu: () => {},
    ...overrides,
  })
}

function flatIds(bridge: ReturnType<typeof createBridge>): string[] {
  return bridge.moreMenuSections.value.flatMap((section) =>
    section.items.map((item) => item.id),
  )
}

describe('useReaderCommandBridge', () => {
  it('groups the remaining tools and drops entries already in the toolbar or footer', () => {
    const bridge = createBridge()
    const sections = bridge.moreMenuSections.value
    const ids = flatIds(bridge)

    expect(sections.map((section) => section.label)).toEqual(['阅读', '工具', '窗口'])
    expect(ids.slice(0, 4)).toEqual([
      'reader.rsvp',
      'reader.paragraphMode',
      'reader.autoScroll',
      'reader.toggleFlow',
    ])

    for (const duplicate of [
      'reader.toggleSidebar',
      'reader.toggleSettings',
      'reader.search',
      'reader.toggleRuler',
      'reader.openChapterRules',
      'reader.pdfZoomIn',
      'reader.pdfZoomOut',
      'reader.toggleChromePin',
    ]) {
      expect(ids).not.toContain(duplicate)
    }

    const termHighlights = sections[1]!.items.find(
      (item) => item.id === 'reader.termHighlights',
    )
    expect(termHighlights?.label).toBe('内容上色设置')
    expect(sections[0]!.items[0]?.shortcut).toBeTruthy()
  })

  it('filters disabled commands and marks the active window state', () => {
    const list = commands()
    const rsvp = list.find((command) => command.id === 'reader.rsvp')
    if (rsvp) rsvp.when = () => false

    const bridge = createBridge({
      commands: ref(list),
      fullscreen: ref(true),
    })

    const ids = flatIds(bridge)
    expect(ids).not.toContain('reader.rsvp')
    expect(
      bridge.moreMenuSections.value
        .flatMap((section) => section.items)
        .find((item) => item.id === 'reader.toggleFullscreen')?.active,
    ).toBe(true)
  })

  it('adds the compact companion header entries at the top', () => {
    const bridge = createBridge({ companion: true })
    const sections = bridge.moreMenuSections.value

    expect(sections[0]?.label).toBe('浏览')
    expect(sections[0]?.items.map((item) => item.id)).toEqual([
      'reader.toggleSidebar',
      'reader.search',
    ])
    expect(sections[0]?.items[0]?.active).toBe(true)
    expect(flatIds(bridge)).not.toContain('reader.toggleSettings')
  })

  it('skips missing command ids instead of falling back to the first command', () => {
    const list = commands().filter((command) => command.id !== 'reader.rsvp')
    const bridge = createBridge({ commands: ref(list) })

    expect(flatIds(bridge)).not.toContain('reader.rsvp')
    expect(flatIds(bridge).filter((id) => id === 'reader.nextPage')).toHaveLength(0)
  })

  it('runs the selected command and closes the menu', () => {
    const closeMenu = vi.fn()
    const bridge = createBridge({ closeMenu })
    const item = bridge.moreMenuSections.value[0]!.items[0]!

    bridge.onMoreSelect(item)

    expect(closeMenu).toHaveBeenCalledOnce()
    expect(item.command.run).toHaveBeenCalledOnce()
  })
})
