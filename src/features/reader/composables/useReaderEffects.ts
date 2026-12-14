import { nextTick, watch } from 'vue'
import { toIpcError } from '@/services/ipc/invoke'
import type { ReaderContentStyle } from '../services/readerAdapter'
import type { ReaderPreferences } from '../services/readerPreferences'
import type { ContentColorSettings, TermHighlight } from '@/types/app'
import type { ReaderNoticeFn } from './useReaderNotice'

type ReaderMode = 'epub' | 'text' | 'pdf' | null

interface ReaderEffectsState {
  preferences: { readonly value: ReaderPreferences }
  mode: { readonly value: ReaderMode }
  rsvpActive: { readonly value: boolean }
  paragraphMode: { readonly value: boolean }
  termHighlights: { readonly value: TermHighlight[] }
  contentColorSettings: { readonly value: ContentColorSettings }
  textParagraphs: { readonly value: unknown[] }
  textChapterIndex: { readonly value: number }
  effectiveTheme: { readonly value: string }
  chapterRules: { readonly value: unknown[] }
  readerContentStyle: { readonly value: ReaderContentStyle }
  readerPalette: { readonly value: unknown }
  readerSettingsOpen: { readonly value: boolean }
  sidebarOpen: { readonly value: boolean }
  chapterRulesOpen: { readonly value: boolean }
  moreMenuOpen: { readonly value: boolean }
  pdfInfoOpen: { readonly value: boolean }
  termHighlightsOpen: { readonly value: boolean }
  searchOpen: { readonly value: boolean }
  chromeVisible: { readonly value: boolean }
}

interface ReaderEffectsActions {
  exitRsvp: (persistPosition?: boolean) => void
  exitParagraphMode: () => void
  setEpubFlow: (flow: ReaderPreferences['readerFlow']) => Promise<void>
  setEpubSpread: (spread: ReaderPreferences['readerSpread']) => Promise<void>
  setPdfRotation: (rotation: number) => void
  setReaderStyle: (style: ReaderContentStyle) => void
  renderHighlights: () => void
  applyTermColoring: () => void
  applyTextChapters: () => void
  hasOpenPanel: () => boolean
  revealChrome: (delay?: number) => void
  scheduleChromeHide: (delay?: number) => void
  refreshMask: () => void
  showNotice: ReaderNoticeFn
}

interface ReaderEffectsOptions {
  state: ReaderEffectsState
  actions: ReaderEffectsActions
}

/**
 * 阅读器状态副作用：排版、配色、高亮、章节规则与工具栏显隐。
 */
export function useReaderEffects(options: ReaderEffectsOptions) {
  const { state, actions } = options

  watch(
    () => state.preferences.value.readerFlow,
    async (flow) => {
      if (state.mode.value !== 'epub') return

      if (state.rsvpActive.value) actions.exitRsvp(false)
      if (state.paragraphMode.value) actions.exitParagraphMode()

      try {
        await actions.setEpubFlow(flow)
        actions.renderHighlights()
        actions.applyTermColoring()
      } catch (cause) {
        actions.showNotice(toIpcError(cause).message, 'error')
      }
    },
  )

  watch(
    () => state.preferences.value.readerSpread,
    async (spread) => {
      if (state.mode.value !== 'epub') return
      if (state.preferences.value.readerFlow !== 'paginated') return

      if (state.rsvpActive.value) actions.exitRsvp(false)
      if (state.paragraphMode.value) actions.exitParagraphMode()

      try {
        await actions.setEpubSpread(spread)
        actions.renderHighlights()
        actions.applyTermColoring()
      } catch (cause) {
        actions.showNotice(toIpcError(cause).message, 'error')
      }
    },
  )

  watch(
    () => state.preferences.value.pdfRotation,
    (rotation) => {
      if (state.mode.value === 'pdf') {
        actions.setPdfRotation(rotation)
      }
    },
  )

  watch(
    () => state.readerContentStyle.value,
    (style) => {
      if (state.mode.value === 'epub') {
        actions.setReaderStyle(style)
      }
    },
    { deep: true },
  )

  watch(state.readerPalette, () => {
    if (state.mode.value === 'epub') {
      actions.renderHighlights()
    }

    actions.applyTermColoring()
  })

  watch(
    state.termHighlights,
    () => {
      actions.applyTermColoring()
    },
    { deep: true },
  )

  watch(
    state.contentColorSettings,
    () => {
      actions.applyTermColoring()
    },
    { deep: true },
  )

  watch(
    () => state.textParagraphs.value,
    () => {
      if (state.mode.value === 'text') actions.applyTermColoring()
    },
    { flush: 'post' },
  )

  watch(
    () => state.textChapterIndex.value,
    () => {
      if (state.mode.value === 'text') actions.applyTermColoring()
    },
    { flush: 'post' },
  )

  watch(state.effectiveTheme, () => {
    actions.applyTermColoring()
  })

  watch(
    state.mode,
    () => {
      if (state.mode.value) actions.applyTermColoring()
    },
    { flush: 'post' },
  )

  watch(
    state.chapterRules,
    () => {
      if (state.mode.value === 'text') {
        actions.applyTextChapters()
      }
    },
    { deep: true },
  )

  watch(
    [
      state.readerSettingsOpen,
      state.sidebarOpen,
      state.chapterRulesOpen,
      state.moreMenuOpen,
      state.pdfInfoOpen,
      state.termHighlightsOpen,
      state.searchOpen,
    ],
    () => {
      if (actions.hasOpenPanel()) {
        actions.revealChrome()
      } else if (!state.preferences.value.chromePinned) {
        actions.scheduleChromeHide(500)
      }
    },
  )

  watch(
    () => state.preferences.value.chromePinned,
    (pinned) => {
      if (pinned) {
        actions.revealChrome()
      } else {
        actions.scheduleChromeHide(1000)
      }
    },
  )

  watch(
    [
      () => state.preferences.value.chromePinned,
      () => state.preferences.value.stickyChapterTitle,
      state.chromeVisible,
    ],
    async () => {
      await nextTick()
      actions.refreshMask()
    },
  )
}
