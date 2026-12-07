import { computed } from 'vue'
import {
  formatShortcut,
  useReaderCommandHandler,
  type ReaderCommand,
} from '../services/readerCommands'
import type { ReaderMoreMenuItem } from '../components/readerMoreMenuTypes'

interface ReaderCommandBridgeOptions {
  commands: { readonly value: ReaderCommand[] }
  sidebarOpen: { readonly value: boolean }
  readerSettingsOpen: { readonly value: boolean }
  searchOpen: { readonly value: boolean }
  readingRuler: { readonly value: boolean }
  fullscreen: { readonly value: boolean }
  chromePinned: { readonly value: boolean }
  closeMenu: () => void
}

const MORE_MENU_IDS = [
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

/**
 * 命令服务的页面接线：注册快捷键、生成更多菜单项并处理菜单选择。
 * 命令定义仍由页面提供，这里只负责投影与注册。
 */
export function useReaderCommandBridge(options: ReaderCommandBridgeOptions) {
  const {
    commands,
    sidebarOpen,
    readerSettingsOpen,
    searchOpen,
    readingRuler,
    fullscreen,
    chromePinned,
    closeMenu,
  } = options

  function commandFor(id: string): ReaderCommand {
    return commands.value.find((command) => command.id === id) ?? commands.value[0]!
  }

  const moreMenuItems = computed<ReaderMoreMenuItem[]>(() =>
    MORE_MENU_IDS.map((id) => commandFor(id))
      .filter((command) => !command.when || command.when())
      .map((command) => ({
        id: command.id,
        label: command.label,
        shortcut: command.keys[0] ? formatShortcut(command.keys[0]) : '',
        active:
          command.id === 'reader.toggleSidebar'
            ? sidebarOpen.value
            : command.id === 'reader.toggleSettings'
              ? readerSettingsOpen.value
              : command.id === 'reader.search'
                ? searchOpen.value
                : command.id === 'reader.toggleRuler'
                  ? readingRuler.value
                  : command.id === 'reader.toggleFullscreen'
                    ? fullscreen.value
                    : command.id === 'reader.toggleChromePin'
                      ? chromePinned.value
                      : false,
        command,
      })),
  )

  function onMoreSelect(item: ReaderMoreMenuItem) {
    closeMenu()
    item.command.run()
  }

  useReaderCommandHandler(() => commands.value)

  return { commandFor, moreMenuItems, onMoreSelect }
}
