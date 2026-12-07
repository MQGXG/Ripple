import { describe, expect, it, vi } from 'vitest'
import { nextTick, ref } from 'vue'
import { defaultReaderPreferences } from '@/features/reader/services/readerPreferences'
import { useReaderBookSwitch } from '@/features/reader/composables/useReaderBookSwitch'

function setup() {
  const bookId = ref('book-1')
  const state = {
    mode: ref<'epub' | 'text' | 'pdf' | null>('text'),
    selection: ref<unknown>({ text: 'x' }),
    toc: ref([{ id: 'c1' }]),
    pdfOutline: ref([{ id: 'p1' }]),
    pdfPage: ref(3),
    pdfPageCount: ref(10),
    pdfPageInput: ref('3'),
    pdfMetadata: ref({ title: 'x' }),
    pdfInfoOpen: ref(true),
    termHighlights: ref([{ id: 't1' }]),
    termHighlightsOpen: ref(true),
    termInitialTerms: ref('x'),
    textSource: ref('text'),
    textChapters: ref([{ title: '一' }]),
    textChapterIndex: ref(2),
    editingReaderNoteId: ref('n1'),
    readerNoteDraft: ref('draft'),
    noteComposer: { open: true },
    editingHighlightId: ref('h1'),
    annotationDraft: ref('note'),
    editingExcerptId: ref('e1'),
    excerptNoteDraft: ref('enote'),
    detail: ref({ id: 'book-1' }),
    activeFile: ref({ id: 'f1' }),
  }
  const actions = {
    exitRsvp: vi.fn(),
    exitParagraphMode: vi.fn(),
    stopReadingSession: vi.fn(),
    closeSearch: vi.fn(),
    resetRulerWheelState: vi.fn(),
    centerRuler: vi.fn(),
    flushProgress: vi.fn(),
    destroyEngine: vi.fn(),
    resetProgress: vi.fn(),
    resetBookmarks: vi.fn(),
    resetHighlights: vi.fn(),
    resetExcerpts: vi.fn(),
    resetReaderNotes: vi.fn(),
    loadBackground: vi.fn(async () => {}),
    openReader: vi.fn(async () => {}),
  }

  useReaderBookSwitch({
    bookId,
    preferences: ref({ ...defaultReaderPreferences, readingRuler: false }),
    state,
    actions,
  })

  return { bookId, state, actions }
}

describe('useReaderBookSwitch', () => {
  it('resets reader state and reopens on book change', async () => {
    const { bookId, state, actions } = setup()

    bookId.value = 'book-2'
    await nextTick()

    expect(actions.exitRsvp).toHaveBeenCalledWith(false)
    expect(actions.stopReadingSession).toHaveBeenCalled()
    expect(actions.resetProgress).toHaveBeenCalled()
    expect(state.mode.value).toBeNull()
    expect(state.textChapters.value).toEqual([])
    expect(state.textChapterIndex.value).toBe(0)
    expect(state.pdfPage.value).toBe(1)
    expect(state.noteComposer.open).toBe(false)
    expect(actions.loadBackground).toHaveBeenCalledWith('book-2')
    expect(actions.openReader).toHaveBeenCalled()
  })

  it('ignores the same book id', async () => {
    const { state, actions } = setup()

    state.mode.value = 'text'
    await nextTick()

    expect(actions.openReader).not.toHaveBeenCalled()
  })
})
