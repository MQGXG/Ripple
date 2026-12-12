import { computed } from 'vue'
import {
  formatShortcut,
  useReaderCommandHandler,
  type ReaderCommand,
} from '../services/readerCommands'
import type {
  ReaderMoreMenuItem,
  ReaderMoreMenuSection,
} from '../components/readerMoreMenuTypes'

interface ReaderCommandBridgeOptions {
  commands: { readonly value: ReaderCommand[] }
  companion?: boolean
  sidebarOpen: { readonly value: boolean }
  searchOpen: { readonly value: boolean }
  fullscreen: { readonly value: boolean }
  closeMenu: () => void
}

interface ReaderMenuSectionConfig {
  label: string
  ids: string[]
}

/**
 * 「更多」只放没有常驻入口的工具与窗口操作。
 * 侧栏 / 阅读设置 / 搜索 / PDF 加减缩放 / 阅读尺 / 章节规则 / 固定工具栏
 * 已有顶栏、底栏或阅读设置面板入口，不再重复投影。
 * 伴读窗顶栏精简，额外提供侧栏与搜索。
 */
const MORE_MENU_SECTIONS: ReaderMenuSectionConfig[] = [
  {
    label: '阅读',
    ids: ['reader.rsvp', 'reader.paragraphMode', 'reader.autoScroll', 'reader.toggleFlow'],
  },
  {
    label: '工具',
    ids: [
      'reader.termHighlights',
      'reader.pdfZoomReset',
      'reader.pdfRotate',
      'reader.pdfInfo',
    ],
  },
  {
    label: '窗口',
    ids: [
      'reader.toggleFullscreen',
      'reader.openCompanion',
      'reader.openWindow',
      'reader.dockWindow',
      'reader.companionTop',
      'reader.companionTaskbar',
      'reader.companionDim',
    ],
  },
]

const COMPANION_MENU_SECTION: ReaderMenuSectionConfig = {
  label: '浏览',
  ids: ['reader.toggleSidebar', 'reader.search'],
}

const LABEL_OVERRIDES: Record<string, string> = {
  'reader.termHighlights': '内容上色设置',
}

/**
 * 命令服务的页面接线：注册快捷键、生成更多菜单分组并处理菜单选择。
 * 命令定义仍由页面提供，这里只负责投影与注册。
 */
export function useReaderCommandBridge(options: ReaderCommandBridgeOptions) {
  const {
    commands,
    companion = false,
    sidebarOpen,
    searchOpen,
    fullscreen,
    closeMenu,
  } = options

  function findCommand(id: string): ReaderCommand | null {
    return commands.value.find((command) => command.id === id) ?? null
  }

  function isActive(command: ReaderCommand): boolean {
    switch (command.id) {
      case 'reader.toggleSidebar':
        return sidebarOpen.value
      case 'reader.search':
        return searchOpen.value
      case 'reader.toggleFullscreen':
        return fullscreen.value
      default:
        return false
    }
  }

  function projectSection(config: ReaderMenuSectionConfig): ReaderMoreMenuSection {
    const items: ReaderMoreMenuItem[] = []

    for (const id of config.ids) {
      const command = findCommand(id)

      // 找不到的命令直接跳过，不能回退成第一条命令，否则菜单会出现重复项。
      if (!command) continue
      if (command.when && !command.when()) continue

      items.push({
        id: command.id,
        label: LABEL_OVERRIDES[command.id] ?? command.label,
        shortcut: command.keys[0] ? formatShortcut(command.keys[0]) : '',
        active: isActive(command),
        command,
      })
    }

    return { label: config.label, items }
  }

  const moreMenuSections = computed<ReaderMoreMenuSection[]>(() => {
    const configs = companion
      ? [COMPANION_MENU_SECTION, ...MORE_MENU_SECTIONS]
      : MORE_MENU_SECTIONS

    return configs.map(projectSection).filter((section) => section.items.length > 0)
  })

  function onMoreSelect(item: ReaderMoreMenuItem) {
    closeMenu()
    item.command.run()
  }

  useReaderCommandHandler(() => commands.value)

  return { moreMenuSections, onMoreSelect }
}
