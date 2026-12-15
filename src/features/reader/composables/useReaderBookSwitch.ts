import { nextTick, watch } from 'vue'
import type { ReaderPreferences } from '../services/readerPreferences'

interface ReaderBookSwitchState {
  mode: { value: 'epub' | 'text' | 'pdf' | null }
  selection: { value: unknown }
  toc: { value: unknown[] }
  pdfOutline: { value: unknown[] }
  pdfPage: { value: number }
  pdfPageCount: { value: number }
  pdfPageInput: { value: string }
  pdfMetadata: { value: unknown }
  pdfInfoOpen: { value: boolean }
  termHighlights: { value: unknown[] }
  termHighlightsOpen: { value: boolean }
  termInitialTerms: { value: string }
  textSource: { value: string }
  textChapters: { value: unknown[] }
  textChapterIndex: { value: number }
  editingReaderNoteId: { value: string | null }
  readerNoteDraft: { value: string }
  noteComposer: { open: boolean }
  editingHighlightId: { value: string | null }
  annotationDraft: { value: string }
  editingExcerptId: { value: string | null }
  excerptNoteDraft: { value: string }
  detail: { value: unknown }
  activeFile: { value: unknown }
}

interface ReaderBookSwitchActions {
  exitRsvp: (persistPosition?: boolean) => void
  exitParagraphMode: () => void
  stopReadingSession: () => void
  closeSearch: () => void
  resetRulerWheelState: () => void
  centerRuler: () => void
  flushProgress: () => void | Promise<void>
  destroyEngine: () => void
  resetProgress: () => void
  resetBookmarks: () => void
  resetHighlights: () => void
  resetExcerpts: () => void
  resetReaderNotes: () => void
  loadBackground: (bookId: string) => Promise<void>
  openReader: () => Promise<void>
}

interface ReaderBookSwitchOptions {
  bookId: { readonly value: string }
  preferences: { readonly value: ReaderPreferences }
  state: ReaderBookSwitchState
  actions: ReaderBookSwitchActions
}

/**
 * 切换书籍时重置阅读器状态并重新打开。
 */
export function useReaderBookSwitch(options: ReaderBookSwitchOptions) {
  const { bookId, preferences, state, actions } = options

  function switchBook(next: string, previous: string): void {
    if (!next || !previous || next === previous) return

    actions.exitRsvp(false)
    actions.exitParagraphMode()
    actions.stopReadingSession()
    actions.closeSearch()
    actions.resetRulerWheelState()
    if (preferences.value.readingRuler) void nextTick(actions.centerRuler)
    void actions.flushProgress()
    actions.destroyEngine()
    actions.resetProgress()

    state.mode.value = null
    state.selection.value = null
    state.toc.value = []
    state.pdfOutline.value = []
    state.pdfPage.value = 1
    state.pdfPageCount.value = 0
    state.pdfPageInput.value = '1'
    state.pdfMetadata.value = null
    state.pdfInfoOpen.value = false
    state.termHighlights.value = []
    state.termHighlightsOpen.value = false
    state.termInitialTerms.value = ''
    state.textSource.value = ''
    state.textChapters.value = []
    state.textChapterIndex.value = 0
    actions.resetBookmarks()
    actions.resetHighlights()
    actions.resetExcerpts()
    actions.resetReaderNotes()
    state.editingReaderNoteId.value = null
    state.readerNoteDraft.value = ''
    state.noteComposer.open = false
    state.editingHighlightId.value = null
    state.annotationDraft.value = ''
    state.editingExcerptId.value = null
    state.excerptNoteDraft.value = ''
    state.detail.value = null
    state.activeFile.value = null

    void actions.loadBackground(next)
    void actions.openReader()
  }

  watch(() => bookId.value, switchBook)
}
