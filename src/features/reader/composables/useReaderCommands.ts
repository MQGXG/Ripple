import { computed } from 'vue'
import type { ReaderCommand } from '../services/readerCommands'
import type { ReaderPreferences } from '../services/readerPreferences'

type ReaderMode = 'epub' | 'text' | 'pdf' | null

interface ReaderCommandState {
  readerSettingsOpen: { readonly value: boolean }
  chapterRulesOpen: { readonly value: boolean }
  moreMenuOpen: { readonly value: boolean }
  pdfInfoOpen: { readonly value: boolean }
  termHighlightsOpen: { readonly value: boolean }
  selection: { readonly value: unknown }
  mode: { readonly value: ReaderMode }
  preferences: { readonly value: ReaderPreferences }
  companion: boolean
  detached: boolean
  rsvpActive: { readonly value: boolean }
  paragraphMode: { readonly value: boolean }
  autoScrollActive: { readonly value: boolean }
  autoScrollPaused: { readonly value: boolean }
  canAutoScroll: { readonly value: boolean }
  companionAlwaysOnTop: { readonly value: boolean }
  companionSkipTaskbar: { readonly value: boolean }
  companionDimOnLeave: { readonly value: boolean }
}

interface ReaderCommandActions {
  nextPage: () => void
  prevPage: () => void
  toggleSidebar: () => void
  toggleReaderSettings: () => void
  toggleSearch: () => void
  toggleReadingRuler: () => void
  toggleFullscreen: () => void
  zoomPdf: (direction: number) => void
  updatePreferences: (patch: Partial<ReaderPreferences>) => void
  rotatePdf: () => void
  openPdfInfo: () => void
  openTermHighlights: () => void
  toggleChromePin: () => void
  exitRsvp: (persistPosition?: boolean) => void
  startRsvp: () => void
  toggleParagraphMode: () => void
  exitParagraphMode: () => void
  startAutoScroll: () => void
  toggleAutoScroll: () => void
  openChapterRules: () => void
  toggleCompanionAlwaysOnTop: () => void
  toggleCompanionSkipTaskbar: () => void
  toggleCompanionDimOnLeave: () => void
  openCompanion: () => void
  openDetachedWindow: () => void
  dockToMainWindow: () => void
  closeTopLayer: () => void
}

interface ReaderCommandsOptions {
  state: ReaderCommandState
  actions: ReaderCommandActions
}

/**
 * 阅读器命令清单。只定义 id / 快捷键 / 可用条件 / 动作，不负责注册。
 */
export function useReaderCommands(options: ReaderCommandsOptions) {
  const { state, actions } = options

  const commands = computed<ReaderCommand[]>(() => [
    {
      id: 'reader.nextPage',
      label: '下一页',
      keys: ['ArrowRight', 'PageDown'],
      when: () =>
        !state.readerSettingsOpen.value &&
        !state.chapterRulesOpen.value &&
        !state.moreMenuOpen.value &&
        !state.pdfInfoOpen.value &&
        !state.termHighlightsOpen.value &&
        !state.selection.value,
      run: actions.nextPage,
    },
    {
      id: 'reader.prevPage',
      label: '上一页',
      keys: ['ArrowLeft', 'PageUp'],
      when: () =>
        !state.readerSettingsOpen.value &&
        !state.chapterRulesOpen.value &&
        !state.moreMenuOpen.value &&
        !state.pdfInfoOpen.value &&
        !state.termHighlightsOpen.value &&
        !state.selection.value,
      run: actions.prevPage,
    },
    {
      id: 'reader.toggleSidebar',
      label: '切换侧栏',
      keys: ['Mod+B'],
      run: actions.toggleSidebar,
    },
    {
      id: 'reader.toggleSettings',
      label: '阅读设置',
      keys: ['Mod+,'],
      run: actions.toggleReaderSettings,
    },
    {
      id: 'reader.search',
      label: '搜索本书',
      keys: ['Mod+F'],
      run: actions.toggleSearch,
    },
    {
      id: 'reader.toggleRuler',
      label: state.preferences.value.readingRuler ? '关闭阅读尺' : '开启阅读尺',
      keys: [],
      run: actions.toggleReadingRuler,
    },
    {
      id: 'reader.toggleFullscreen',
      label: '全屏',
      keys: ['F11'],
      run: actions.toggleFullscreen,
    },
    {
      id: 'reader.openChapterRules',
      label: '章节规则',
      keys: [],
      when: () => state.mode.value === 'text',
      run: actions.openChapterRules,
    },
    {
      id: 'reader.pdfZoomIn',
      label: '放大 PDF',
      keys: [],
      when: () => state.mode.value === 'pdf',
      run: () => actions.zoomPdf(1),
    },
    {
      id: 'reader.pdfZoomOut',
      label: '缩小 PDF',
      keys: [],
      when: () => state.mode.value === 'pdf',
      run: () => actions.zoomPdf(-1),
    },
    {
      id: 'reader.pdfZoomReset',
      label: 'PDF 适应宽度',
      keys: [],
      when: () => state.mode.value === 'pdf' && state.preferences.value.pdfZoom !== 1,
      run: () => actions.updatePreferences({ pdfZoom: 1 }),
    },
    {
      id: 'reader.pdfRotate',
      label: '旋转 PDF 90°',
      keys: [],
      when: () => state.mode.value === 'pdf',
      run: actions.rotatePdf,
    },
    {
      id: 'reader.pdfInfo',
      label: 'PDF 信息',
      keys: [],
      when: () => state.mode.value === 'pdf',
      run: actions.openPdfInfo,
    },
    {
      id: 'reader.termHighlights',
      label: '内容上色',
      keys: [],
      when: () => state.mode.value !== null,
      run: actions.openTermHighlights,
    },
    {
      id: 'reader.toggleChromePin',
      label: state.preferences.value.chromePinned ? '取消固定工具栏' : '固定工具栏',
      keys: [],
      run: actions.toggleChromePin,
    },
    {
      id: 'reader.rsvp',
      label: state.rsvpActive.value ? '退出快读' : '快读',
      keys: [],
      when: () => state.mode.value === 'text' || state.mode.value === 'epub',
      run: () => {
        if (state.rsvpActive.value) actions.exitRsvp()
        else actions.startRsvp()
      },
    },
    {
      id: 'reader.paragraphMode',
      label: state.paragraphMode.value ? '退出段落模式' : '段落模式',
      keys: [],
      when: () => state.mode.value === 'text' || state.mode.value === 'epub',
      run: () => {
        if (state.rsvpActive.value) actions.exitRsvp(false)
        actions.toggleParagraphMode()
      },
    },
    {
      id: 'reader.autoScroll',
      label: state.autoScrollActive.value
        ? state.autoScrollPaused.value
          ? '继续自动滚动'
          : '暂停自动滚动'
        : '自动滚动',
      keys: [],
      when: () => state.canAutoScroll.value,
      run: () => {
        if (!state.autoScrollActive.value) {
          if (state.rsvpActive.value) actions.exitRsvp(false)
          if (state.paragraphMode.value) actions.exitParagraphMode()
          actions.startAutoScroll()
        } else {
          actions.toggleAutoScroll()
        }
      },
    },
    {
      id: 'reader.toggleFlow',
      label: state.preferences.value.readerFlow === 'scrolled' ? '翻页阅读' : '滚动阅读',
      keys: [],
      when: () => state.mode.value === 'epub',
      run: () => {
        actions.updatePreferences({
          readerFlow:
            state.preferences.value.readerFlow === 'scrolled' ? 'paginated' : 'scrolled',
        })
      },
    },
    {
      id: 'reader.companionTop',
      label: state.companionAlwaysOnTop.value ? '取消置顶' : '窗口置顶',
      keys: [],
      when: () => state.companion,
      run: actions.toggleCompanionAlwaysOnTop,
    },
    {
      id: 'reader.companionTaskbar',
      label: state.companionSkipTaskbar.value ? '显示任务栏图标' : '隐藏任务栏图标',
      keys: [],
      when: () => state.companion,
      run: actions.toggleCompanionSkipTaskbar,
    },
    {
      id: 'reader.companionDim',
      label: state.companionDimOnLeave.value ? '关闭离开弱化' : '开启离开弱化',
      keys: [],
      when: () => state.companion,
      run: actions.toggleCompanionDimOnLeave,
    },
    {
      id: 'reader.openCompanion',
      label: '伴读窗',
      keys: [],
      when: () => !state.companion && state.mode.value !== null,
      run: actions.openCompanion,
    },
    {
      id: 'reader.openWindow',
      label: '独立阅读窗',
      keys: [],
      when: () => !state.detached && state.mode.value !== null,
      run: actions.openDetachedWindow,
    },
    {
      id: 'reader.dockWindow',
      label: '收回主窗',
      keys: [],
      when: () => state.detached,
      run: actions.dockToMainWindow,
    },
    {
      id: 'reader.escape',
      label: '关闭浮层',
      keys: ['Escape'],
      allowInEditable: true,
      run: actions.closeTopLayer,
    },
  ])

  return { commands }
}
