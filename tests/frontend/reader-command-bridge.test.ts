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
    keys: index === 0 ? ['Mod+B'] : [],
    run: vi.fn(),
  }))
}

describe('useReaderCommandBridge', () => {
  it('projects menu items, filters disabled commands and marks active state', () => {
    const list = commands()
    list[1] = { ...list[1]!, when: () => false }

    const bridge = useReaderCommandBridge({
      commands: ref(list),
      sidebarOpen: ref(true),
      readerSettingsOpen: ref(false),
      searchOpen: ref(false),
      readingRuler: ref(false),
      fullscreen: ref(false),
      chromePinned: ref(true),
      closeMenu: () => {},
    })

    const items = bridge.moreMenuItems.value

    expect(items).toHaveLength(IDS.length - 1)
    expect(items.find((item) => item.id === 'reader.toggleSidebar')?.active).toBe(true)
    expect(items.find((item) => item.id === 'reader.toggleChromePin')?.active).toBe(true)
    expect(items.find((item) => item.id === 'reader.toggleSidebar')?.shortcut).toBeTruthy()
  })

  it('runs the selected command and closes the menu', () => {
    const list = commands()
    const closeMenu = vi.fn()
    const bridge = useReaderCommandBridge({
      commands: ref(list),
      sidebarOpen: ref(false),
      readerSettingsOpen: ref(false),
      searchOpen: ref(false),
      readingRuler: ref(false),
      fullscreen: ref(false),
      chromePinned: ref(false),
      closeMenu,
    })

    const item = bridge.moreMenuItems.value[0]!
    bridge.onMoreSelect(item)

    expect(closeMenu).toHaveBeenCalledOnce()
    expect(item.command.run).toHaveBeenCalledOnce()
  })
})
