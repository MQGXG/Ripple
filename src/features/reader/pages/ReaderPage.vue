<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch, watchEffect } from 'vue'
import { RouterLink, useRoute } from 'vue-router'
import { getCurrentWindow } from '@/platform/window'
import { useReaderWindow } from '@/features/reader/composables/useReaderWindow'
import { useReaderStore } from '@/features/reader/stores/readerStore'
import { useReaderDocument } from '@/features/reader/composables/useReaderDocument'
import { useReaderExcerpts } from '@/features/reader/composables/useReaderExcerpts'
import { useReaderProgress } from '@/features/reader/composables/useReaderProgress'
import { useReaderPagination } from '@/features/reader/composables/useReaderPagination'
import { useReaderSelectionActions } from '@/features/reader/composables/useReaderSelectionActions'
import { useReaderSearch } from '@/features/reader/composables/useReaderSearch'
import {
  type ReaderLocation,
  type ReaderLocator,
  type ReaderTocItem,
} from '@/features/reader/services/readerAdapter'
import { parseReaderLocator } from '@/features/reader/services/readerUtils'
import { useReaderEngine } from '@/features/reader/composables/useReaderEngine'
import { useReaderChrome } from '@/features/reader/composables/useReaderChrome'
import { useReaderRuler } from '@/features/reader/composables/useReaderRuler'
import { useReaderSelection } from '@/features/reader/composables/useReaderSelection'
import { useReaderParagraphMode } from '@/features/reader/composables/useReaderParagraphMode'
import { useReaderPanels } from '@/features/reader/composables/useReaderPanels'
import { useReaderLists } from '@/features/reader/composables/useReaderLists'
import { useReaderTextSegments } from '@/features/reader/composables/useReaderTextSegments'
import { useReaderViewMeta } from '@/features/reader/composables/useReaderViewMeta'
import { useReaderEffects } from '@/features/reader/composables/useReaderEffects'
import { useReaderCursor } from '@/features/reader/composables/useReaderCursor'
import type { PdfMetadata } from '@/features/reader/services/pdfReader'
import ReaderSettingsPanel from '@/features/reader/components/ReaderSettingsPanel.vue'
import ReaderSidebar from '@/features/reader/components/ReaderSidebar.vue'
import ReaderSelectionToolbar from '@/features/reader/components/ReaderSelectionToolbar.vue'
import ReaderAutoScrollBar from '@/features/reader/components/ReaderAutoScrollBar.vue'
import ReaderParagraphBar from '@/features/reader/components/ReaderParagraphBar.vue'
import ReaderRsvpOverlay from '@/features/reader/components/ReaderRsvpOverlay.vue'
import ReaderFooter from '@/features/reader/components/ReaderFooter.vue'
import ReaderHeader from '@/features/reader/components/ReaderHeader.vue'
import ReaderRulerOverlay from '@/features/reader/components/ReaderRulerOverlay.vue'
import ReaderViewport from '@/features/reader/components/ReaderViewport.vue'
import { useReaderRsvp } from '@/features/reader/composables/useReaderRsvp'
import ReaderChapterRulesPanel from '@/features/reader/components/ReaderChapterRulesPanel.vue'
import ReaderPdfInfoPanel from '@/features/reader/components/ReaderPdfInfoPanel.vue'
import ReaderTermHighlightPanel from '@/features/reader/components/ReaderTermHighlightPanel.vue'
import TermHighlightEditDialog from '@/features/reader/components/TermHighlightEditDialog.vue'
import ReaderNoteComposer from '@/features/reader/components/ReaderNoteComposer.vue'
import ReaderMoreMenu from '@/features/reader/components/ReaderMoreMenu.vue'
import ReaderSearchPanel from '@/features/reader/components/ReaderSearchPanel.vue'
import { readerPreferenceLimits } from '@/features/reader/services/readerPreferences'
import { useReaderBackground } from '@/features/reader/services/readerBackground'
import { useReaderAutoScroll } from '@/features/reader/composables/useReaderAutoScroll'
import { useReaderNotice } from '@/features/reader/composables/useReaderNotice'
import {
  isCompanionWindow,
  isDetachedReaderWindow,
  isTauriRuntime,
} from '@/features/reader/services/readerWindows'
import { useReaderChapterRules } from '@/features/reader/composables/useReaderChapterRules'
import { useReaderCommandBridge } from '@/features/reader/composables/useReaderCommandBridge'
import { useReaderCommands } from '@/features/reader/composables/useReaderCommands'
import { useReaderBookmarks } from '@/features/reader/composables/useReaderBookmarks'
import { useReaderNotes } from '@/features/reader/composables/useReaderNotes'
import { useReaderStats } from '@/features/reader/composables/useReaderStats'
import { useReaderPreferencesBridge } from '@/features/reader/composables/useReaderPreferencesBridge'
import { useReaderAnnotations } from '@/features/reader/composables/useReaderAnnotations'
import { useReaderTermHighlights } from '@/features/reader/composables/useReaderTermHighlights'
import { useReaderTermLocate } from '@/features/reader/composables/useReaderTermLocate'
import { useReaderTermActions } from '@/features/reader/composables/useReaderTermActions'
import type { TextChapter } from '@/features/reader/services/textReader'
import type { HighlightColorName } from '@/theme/highlightColors'
import { useAppearance } from '@/theme/useAppearance'

const route = useRoute()
const bookId = computed(() => String(route.params.id ?? ''))
const detached = isDetachedReaderWindow()
const companion = isCompanionWindow()
const windowBoundsKey = companion ? 'companion' : bookId.value

const mode = ref<'epub' | 'text' | 'pdf' | null>(null)
const toc = ref<ReaderTocItem[]>([])
const viewer = ref<HTMLDivElement | null>(null)
const pageRef = ref<HTMLElement | null>(null)
const textViewer = ref<HTMLDivElement | null>(null)
const pdfViewer = ref<HTMLDivElement | null>(null)
const textChapters = ref<TextChapter[]>([])
const textSource = ref('')
const textChapterIndex = ref(0)
const textPercent = ref(0)
const pdfPage = ref(1)
const pdfPageCount = ref(0)
const pdfOutline = ref<ReaderTocItem[]>([])
const pdfPageInput = ref('1')
const pdfMetadata = ref<PdfMetadata | null>(null)
const selectionColor = ref<HighlightColorName>('yellow')
const { notice, showNotice, cleanup: cleanupNotice } = useReaderNotice()

const { effectiveTheme } = useAppearance()
const { effective: backgroundEffective, load: loadBackground } = useReaderBackground()

const {
  preferences,
  updatePreferences,
  resetPreferences,
  readerThemeSide,
  backgroundActive,
  backgroundLayerStyle,
  readerPalette,
  readerThemeVars,
  chromeTopInset,
  chromeBottomInset,
  readerContentStyle,
  readerTextStyle,
  textViewerStyle,
  pdfViewerStyle,
  readerHighlights,
} = useReaderPreferencesBridge({
  companion,
  effectiveTheme,
  backgroundEffective,
})

const {
  visible: chromeVisible,
  fullscreen,
  cleanup: cleanupChrome,
  scheduleHide: scheduleChromeHide,
  revealChrome,
  onChromeEnter,
  onChromeLeave,
  toggleChromePin,
  syncFullscreen,
  toggleFullscreen,
  onFullscreenChange,
} = useReaderChrome({
  preferences,
  updatePreferences,
  hasOpenPanel: () => hasOpenPanel(),
})

const {
  rulerTop,
  rulerHeight,
  textRulerMaskStyle,
  centerRuler,
  scheduleRulerLineSnap,
  resetRulerWheelState,
  resetTextWheel: resetTextWheelAccumulator,
  handleRulerWheel,
  stepRulerByLines,
  onTextViewerWheel,
  onPdfViewerWheel,
  clampRuler,
  refreshMask,
} = useReaderRuler({
  preferences,
  mode,
  pageRef,
  textViewer,
  pdfViewer,
  chromeTopInset,
  chromeBottomInset,
  textChapters,
  textChapterIndex,
  setTextChapter: (index, offset) => setTextChapter(index, offset),
  pauseAutoScroll: () => pauseAutoScrollOnInteraction(),
})

const { chapterRules, chapterRulesOpen, applyTextChapters } = useReaderChapterRules({
  textSource,
  textChapters,
  textChapterIndex,
  scrollText: () => {
    if (textViewer.value) textViewer.value.scrollTop = 0
  },
  onApplied: () => updateTextProgress(),
})

const {
  bookmarks,
  busy: bookmarkBusy,
  error: bookmarkError,
  load: loadBookmarks,
  reset: resetBookmarks,
  add: addBookmark,
  remove: removeBookmark,
  open: openBookmark,
} = useReaderBookmarks({
  bookId,
  currentLocator: () => lastLocation.value?.locator ?? null,
  label: bookmarkLabel,
  applyLocator,
})

const {
  notes: readerNotes,
  busy: readerNoteBusy,
  error: readerNoteError,
  editingId: editingReaderNoteId,
  draft: readerNoteDraft,
  composer: noteComposer,
  load: loadReaderNotes,
  reset: resetReaderNotes,
  saveComposer: saveReaderNoteFromComposer,
  select: selectReaderNote,
  edit: editReaderNote,
  save: saveReaderNote,
  remove: deleteReaderNoteItem,
} = useReaderNotes({
  bookId,
  applyLocator,
  openNotesSidebar: () => openSidebar('notes'),
})

const {
  excerpts,
  busy: excerptBusy,
  error: excerptError,
  editingId: editingExcerptId,
  noteDraft: excerptNoteDraft,
  load: loadExcerpts,
  reset: resetExcerpts,
  createFromSelection: createExcerpt,
  select: selectExcerpt,
  remove: deleteExcerptItem,
  saveNote: saveExcerptNote,
} = useReaderExcerpts({
  bookId,
  applyLocator,
  openExcerptsSidebar: () => openSidebar('excerpts'),
  clearSelection: () => {
    selection.value = null
    adapter.clearSelection()
    window.getSelection()?.removeAllRanges()
  },
})

const {
  cursorIdle,
  reset: resetCursorIdle,
  markActive: markPointerActive,
  cleanup: cleanupCursor,
} = useReaderCursor({
  preferences,
  mode,
  setEpubCursorHidden: (hidden) => adapter.setCursorHidden?.(hidden),
})

const {
  adapter,
  pdfAdapter,
  openEpub,
  openText,
  openPdf,
  destroy: destroyEngine,
} = useReaderEngine({
  preferences,
  mode,
  viewer,
  pdfViewer,
  toc,
  textSource,
  textChapterIndex,
  textPercent,
  pdfOutline,
  pdfPageCount,
  pdfMetadata,
  readerContentStyle,
  applyTextChapters,
  updateTextProgress: () => updateTextProgress(),
  handleEpubLocation,
  handlePdfLocation,
  pdfHighlightOverlays: () => pdfHighlightOverlays.value,
  onEpubSelection: (selected) => {
    selection.value = selected
  },
})

const {
  selection,
  captureTextSelection,
  capturePdfSelection,
  locatorOf: selectionLocator,
  cancel: cancelSelection,
} = useReaderSelection({
  mode,
  textChapterIndex,
  pdfViewer,
  pdfPage: () => pdfAdapter.getPage(),
  currentHref: () => currentHref.value,
  clearAdapterSelection: () => adapter.clearSelection(),
})

const {
  open: searchOpen,
  query: searchQuery,
  matches: searchMatches,
  activeIndex: searchActiveIndex,
  busy: searchBusy,
  error: searchError,
  openPanel: openSearchPanel,
  closePanel: closeSearch,
  run: runSearch,
  select: selectSearchMatch,
  next: nextSearchMatch,
  previous: prevSearchMatch,
} = useReaderSearch({
  mode,
  textChapters,
  textViewer,
  applyLocator,
  epubSearch: (query) => adapter.search(query),
  showEpubHighlight: (cfi) => adapter.showSearchHighlight(cfi),
  pdfSearch: (query) => pdfAdapter.search(query),
  showPdfHighlight: (match) => {
    if (match.locator.type !== 'pdf') return

    pdfAdapter.setSearchHighlight({
      page: match.locator.page,
      start: match.locator.start ?? 0,
      length: match.locator.length ?? 0,
      fill: readerPalette.value.accent,
    })
  },
  clearSearchHighlights: () => {
    adapter.clearSearchHighlight()
    pdfAdapter.setSearchHighlight(null)
  },
})

const {
  location: lastLocation,
  hasLocation,
  percentage,
  currentHref,
  scheduleSave,
  flushProgress,
  resetProgress,
  currentLocatorJson,
  restoreProgress,
} = useReaderProgress({
  bookId,
  resolveBookId: () => detail.value?.id ?? bookId.value,
  applyLocator,
})

const {
  updateTextProgress,
  onTextScroll,
  onPdfScroll,
  setTextChapter,
  goTo,
  nextPage,
  prevPage,
} = useReaderPagination({
  mode,
  preferences,
  textViewer,
  pdfViewer,
  textChapters,
  textChapterIndex,
  textPercent,
  pdfPageInput,
  selection,
  scheduleSave,
  resetRulerWheelState,
  scheduleRulerLineSnap,
  stepRulerByLines,
  engine: {
    displayHref: (href) => adapter.displayHref(href),
    next: () => adapter.next(),
    prev: () => adapter.prev(),
  },
  pdf: {
    goToPage: (page) => pdfAdapter.goToPage(page),
    next: () => pdfAdapter.next(),
    prev: () => pdfAdapter.prev(),
  },
})

const {
  copySelection,
  searchSelection,
  copyCitation,
} = useReaderSelectionActions({
  selection,
  preferences,
  bookTitle: () => detail.value?.title ?? '',
  locatorLabel: (locator) => locatorLabel(locator),
  currentLabel: () => currentLabel.value,
  locatorOf: selectionLocator,
  cancelSelection,
  showNotice,
  openSearch: () => openSearch(),
  setSearchQuery: (query) => {
    searchQuery.value = query
  },
  runSearch,
})

const {
  alwaysOnTop: companionAlwaysOnTop,
  skipTaskbar: companionSkipTaskbar,
  dimOnLeave: companionDimOnLeave,
  dimmed: companionDimmed,
  restoreAndTrackBounds,
  applyCompanionFlags,
  cleanup: cleanupWindow,
  openDetached: openDetachedWindow,
  openCompanion,
  toggleAlwaysOnTop: toggleCompanionAlwaysOnTop,
  toggleSkipTaskbar: toggleCompanionSkipTaskbar,
  toggleDimOnLeave: toggleCompanionDimOnLeave,
  onHeaderPointerDown: onCompanionHeaderPointerDown,
  dockToMain: dockToMainWindow,
} = useReaderWindow({
  companion,
  detached,
  bookId,
  currentLocatorJson,
  flushProgress,
  showNotice,
  windowBoundsKey,
})

const {
  highlights,
  busy: highlightBusy,
  error: highlightError,
  editingId: editingHighlightId,
  annotationDraft,
  load: loadHighlights,
  reset: resetHighlights,
  render: renderHighlights,
  openById: openHighlightById,
  select: selectHighlight,
  add: addHighlight,
  changeColor: changeHighlightColor,
  remove: removeHighlight,
  saveAnnotation,
  removeAnnotation,
} = useReaderAnnotations({
  bookId,
  mode,
  getSelection: () => selection.value,
  selectionLocator,
  applyLocator,
  clearSelection: cancelSelection,
  addEpubHighlight: (cfi, fill, onClick) => adapter.addHighlight(cfi, fill, onClick),
  removeEpubHighlight: (cfi) => adapter.removeHighlight(cfi),
  highlightFill,
  openHighlightsSidebar: () => openSidebar('highlights'),
})

const {
  groups: termHighlights,
  panelOpen: termHighlightsOpen,
  initialTerms: termInitialTerms,
  editOpen: termEditOpen,
  editGroup: termEditGroup,
  editInitialTerms: termEditInitialTerms,
  busy: termGroupBusy,
  error: termGroupError,
  notice: termGroupNotice,
  contentColorSettings,
  load: loadTermHighlights,
  loadSettings: loadTermContentSettings,
  openPanel: openTermHighlightsPanel,
  openFromSelection: openTermHighlightsFromSelectionState,
  openCreate: openCreateTermGroup,
  openEdit: openEditTermGroup,
  remove: deleteTermGroup,
  merge: mergeTermGroups,
  split: splitTermGroup,
  exportFile: exportTermGroups,
  importFile: importTermGroups,
  onSaved: onTermGroupSaved,
  onGroupsChanged: onTermHighlightsChanged,
  onSettingsChanged: onContentColorSettingsChanged,
  toggleColoring: toggleContentColoring,
} = useReaderTermHighlights({
  bookId,
  applyColoring: () => applyTermColoring(),
})

const {
  applyColoring: applyTermColoring,
  openPanelAction: openTermHighlights,
  openFromSelectionAction: openTermHighlightsFromSelection,
} = useReaderTermActions({
  mode,
  textViewer,
  termHighlights,
  contentColorSettings,
  selection,
  openPanel: openTermHighlightsPanel,
  openFromSelection: openTermHighlightsFromSelectionState,
  cancelSelection,
  closeMoreMenu: () => {
    moreMenuOpen.value = false
  },
  setPdfContentColors: (groups, settings) => pdfAdapter.setContentColors(groups, settings),
  setEpubContentColors: (groups, settings) => adapter.setContentColors(groups, settings),
})

const { locate: locateTermGroup } = useReaderTermLocate({
  mode,
  textViewer,
  contentColorSettings,
  enableColoring: toggleContentColoring,
  locateEpubTerm: (term) => adapter.locateTerm(term),
  searchPdf: (term) => pdfAdapter.search(term, 1),
  applyLocator,
  showPdfHighlight: (match) => {
    if (match.locator.type !== 'pdf') return

    pdfAdapter.setSearchHighlight({
      page: match.locator.page,
      start: match.locator.start ?? 0,
      length: match.locator.length ?? 0,
      fill: readerPalette.value.accent,
    })
  },
})

const {
  detail,
  activeFile,
  loading,
  error,
  open: openReader,
} = useReaderDocument({
  bookId,
  openEpub,
  openPdf,
  openText,
  afterOpen: async () => {
    await restoreProgress()
    await loadBookmarks()
    await loadHighlights()
    await loadExcerpts()
    await loadReaderNotes()
    await loadTermHighlights()
    await loadTermContentSettings()

    const queryLocator =
      typeof route.query.locator === 'string' ? parseReaderLocator(route.query.locator) : null

    if (queryLocator) {
      await applyLocator(queryLocator)
    }

    beginReadingSession(bookId.value)
  },
})

const {
  begin: beginReadingSession,
  stop: stopReadingSession,
  onVisibilityChange: onReadingVisibilityChange,
} = useReaderStats({
  mode,
  textViewer,
  textChapters,
  textChapterIndex,
  pdfPage: () => pdfAdapter.getPage(),
  pdfPageCharacters: (pages) => pdfAdapter.estimatePageCharacters(pages),
})

const {
  active: autoScrollActive,
  paused: autoScrollPaused,
  speed: autoScrollSpeed,
  start: startAutoScroll,
  stop: stopAutoScroll,
  toggle: toggleAutoScroll,
  adjustSpeed: adjustAutoScrollSpeed,
  canAutoScroll,
  pauseOnInteraction: pauseAutoScrollOnInteraction,
} = useReaderAutoScroll({
  mode,
  preferences,
  textViewer,
  pdfViewer,
  textChapters,
  textChapterIndex,
  setTextChapter,
  updatePreferences,
  epubScrollElement: () => adapter.scrollElement(),
})

const displayPercent = computed(() =>
  mode.value === 'text' ? textPercent.value : percentage.value,
)
const percentLabel = computed(() => {
  const value = displayPercent.value * 100

  // 长书早期不足 1% 时保留一位小数，避免一直显示 0%。
  return value > 0 && value < 1 ? `${value.toFixed(1)}%` : `${Math.round(value)}%`
})
const currentTextChapter = computed(() => textChapters.value[textChapterIndex.value]?.content ?? '')

const {
  active: rsvpActive,
  paused: rsvpPaused,
  loading: rsvpLoading,
  words: rsvpWords,
  text: rsvpText,
  index: rsvpIndex,
  chapter: rsvpChapter,
  currentWord: rsvpCurrentWord,
  total: rsvpTotal,
  label: rsvpLabel,
  chapters: rsvpChapters,
  start: startRsvp,
  exit: exitRsvp,
  seek: seekRsvp,
  togglePause: toggleRsvpPause,
  selectChapter: selectRsvpChapter,
  setWpm: setRsvpWpm,
  setFontSize: setRsvpFontSize,
  setPunctuationPause: setRsvpPunctuationPause,
  clearTimer: clearRsvpTimer,
} = useReaderRsvp({
  mode,
  textChapters,
  textChapterIndex,
  currentTextChapter: () => currentTextChapter.value,
  currentTextOffset: () => {
    const location = lastLocation.value

    return location?.locator.type === 'text' &&
      location.locator.chapter === textChapterIndex.value
      ? location.locator.offset
      : 0
  },
  applyLocator,
  preferences,
  updatePreferences,
  autoScrollActive,
  stopAutoScroll,
  isParagraphMode: () => paragraphMode.value,
  exitParagraphMode: () => exitParagraphMode(),
  engine: {
    sectionCount: () => adapter.sectionCount(),
    sectionItems: () => adapter.sectionItems(),
    currentSectionIndex: () => adapter.currentSectionIndex(),
    sectionText: (index) => adapter.sectionText(index),
    sectionLabel: (index) => adapter.sectionLabel(index),
    cfiAtTextOffset: (section, start, length) =>
      adapter.cfiAtTextOffset(section, start, length),
    displayCfi: (cfi) => adapter.displayCfi(cfi),
  },
  epubTocLabel: (sectionIndex) => toc.value[sectionIndex]?.label,
  showNotice,
})
const currentTextHighlights = computed(() => {
  return highlights.value.flatMap((highlight) => {
    const locator = parseReaderLocator(highlight.locatorJson)

    if (locator?.type !== 'text' || locator.chapter !== textChapterIndex.value) return []

    const length = locator.length ?? 0

    if (length <= 0) return []

    return {
      start: locator.offset,
      end: locator.offset + length,
      color: highlight.color ?? 'yellow',
    }
  })
})

const searchActiveMatch = computed(() => searchMatches.value[searchActiveIndex.value] ?? null)
const textSearchRange = computed(() => {
  const match = searchActiveMatch.value

  if (mode.value !== 'text' || !match || !match.locator || match.locator.type !== 'text') {
    return null
  }

  if (match.locator.chapter !== textChapterIndex.value) return null

  return {
    start: match.locator.offset,
    end: match.locator.offset + (match.locator.length ?? 0),
  }
})

const { textParagraphs } = useReaderTextSegments({
  currentTextChapter,
  currentTextHighlights,
  textSearchRange,
})

const {
  active: paragraphMode,
  index: paragraphIndex,
  items: paragraphItems,
  loading: paragraphLoading,
  toggle: toggleParagraphMode,
  exit: exitParagraphMode,
  next: nextParagraph,
  previous: prevParagraph,
} = useReaderParagraphMode({
  mode,
  textViewer,
  textChapters,
  textChapterIndex,
  textParagraphs,
  engine: {
    listParagraphs: (sectionIndex) => adapter.listParagraphs(sectionIndex),
    displayCfi: (cfi) => adapter.displayCfi(cfi),
    currentSectionIndex: () => adapter.currentSectionIndex(),
    sectionCount: () => adapter.sectionCount(),
  },
  setTextChapter,
  showNotice,
  autoScrollActive,
  stopAutoScroll,
})

const {
  sidebarOpen,
  sidebarTab,
  readerSettingsOpen,
  moreMenuOpen,
  pdfInfoOpen,
  hasOpenPanel,
  openSidebar,
  toggleSidebar,
  toggleReaderSettings,
  toggleMoreMenu,
  openPdfInfo,
  openSearch,
  toggleSearch,
  closeTopLayer,
} = useReaderPanels({
  mode,
  chapterRulesOpen,
  termHighlightsOpen,
  searchOpen,
  rsvpActive,
  paragraphMode,
  autoScrollActive,
  selection,
  preferences,
  openSearchPanel,
  closeSearch,
  revealChrome,
  scheduleChromeHide,
  exitRsvp,
  exitParagraphMode,
  stopAutoScroll,
  cancelSelection,
})

const {
  currentParagraph,
  paragraphTotal,
  pdfHighlightOverlays,
  panelInsetStyle,
  textWordCount,
  modeLabel,
  pdfZoomLabel,
  tocItems,
  currentLabel,
  activeTocId,
} = useReaderViewMeta({
  mode,
  textChapters,
  textChapterIndex,
  currentTextChapter,
  currentHref,
  toc,
  pdfOutline,
  pdfPage,
  pdfPageCount,
  preferences,
  companion,
  chromeVisible,
  highlights,
  textParagraphs,
  paragraphItems,
  paragraphIndex,
  highlightFill,
})

const readerStore = useReaderStore()

watchEffect(() => {
  readerStore.sync({
    bookId: bookId.value,
    bookTitle: detail.value?.title ?? '',
    mode: mode.value,
    percentage: displayPercent.value,
    label: currentLabel.value,
    loading: loading.value,
    error: error.value,
  })
})

const { locatorLabel, highlightGroups, excerptItems, readerNoteGroups } = useReaderLists({
  textChapters,
  toc,
  highlights,
  excerpts,
  readerNotes,
})

function handleBookChange(next: string, previous: string) {
  if (!next || !previous || next === previous) return

  exitRsvp(false)
  exitParagraphMode()
  stopReadingSession()
  closeSearch()
  resetRulerWheelState()
  if (preferences.value.readingRuler) void nextTick(centerRuler)
  flushProgress()
  destroyEngine()
  resetProgress()

  mode.value = null
  selection.value = null
  toc.value = []
  pdfOutline.value = []
  pdfPage.value = 1
  pdfPageCount.value = 0
  pdfPageInput.value = '1'
  pdfMetadata.value = null
  pdfInfoOpen.value = false
  termHighlights.value = []
  termHighlightsOpen.value = false
  termInitialTerms.value = ''
  textSource.value = ''
  textChapters.value = []
  textChapterIndex.value = 0
  resetBookmarks()
  resetHighlights()
  resetExcerpts()
  resetReaderNotes()
  editingReaderNoteId.value = null
  readerNoteDraft.value = ''
  noteComposer.open = false
  editingHighlightId.value = null
  annotationDraft.value = ''
  editingExcerptId.value = null
  excerptNoteDraft.value = ''
  detail.value = null
  activeFile.value = null

  void loadBackground(next)
  void openReader()
}

watch(bookId, handleBookChange)

function zoomPdf(direction: number) {
  const step = readerPreferenceLimits.pdfZoom.step
  const current = preferences.value.pdfZoom
  const next = current + direction * step

  updatePreferences({ pdfZoom: next })
}

function rotatePdf() {
  updatePreferences({ pdfRotation: preferences.value.pdfRotation + 90 })
}

function commitPdfPage() {
  const parsed = Number.parseInt(pdfPageInput.value, 10)

  if (!Number.isFinite(parsed)) {
    pdfPageInput.value = String(pdfPage.value)
    return
  }

  const target = Math.min(Math.max(1, parsed), Math.max(1, pdfPageCount.value))
  pdfPageInput.value = String(target)
  void pdfAdapter.goToPage(target).catch(() => {})
}

async function applyLocator(locator: ReaderLocator) {
  if (mode.value === 'epub' && locator.type === 'epub') {
    try {
      await adapter.display(locator)
    } catch {
      // 旧定位失效时从当前页继续，不阻断阅读。
    }
    return
  }

  if (mode.value === 'pdf' && locator.type === 'pdf') {
    await pdfAdapter.goToPage(locator.page)
    pdfPageCount.value = pdfAdapter.getPageCount()

    if (locator.start !== undefined) {
      pdfAdapter.scrollToOffset(locator.start)
    }

    return
  }

  if (mode.value === 'text' && locator.type === 'text') {
    await setTextChapter(locator.chapter, 0)
    await nextTick()
    scrollTextToOffset(locator.offset)
  }
}

watch(
  () => route.query.locator,
  (value) => {
    if (typeof value !== 'string' || !value) return

    const locator = parseReaderLocator(value)

    if (locator) void applyLocator(locator)
  },
)

function scrollTextToOffset(offset: number) {
  const container = textViewer.value

  if (!container) return

  let target: HTMLElement | null = null

  for (const paragraph of container.querySelectorAll<HTMLElement>('p[data-text-start]')) {
    const start = Number(paragraph.dataset.textStart ?? 0)

    if (start <= offset) {
      target = paragraph
    } else {
      break
    }
  }

  if (!target) return

  const containerRect = container.getBoundingClientRect()
  const targetRect = target.getBoundingClientRect()
  container.scrollTop += targetRect.top - containerRect.top - 24
  updateTextProgress()
}

function handleEpubLocation(location: ReaderLocation) {
  percentage.value = location.percentage
  currentHref.value = location.locator.type === 'epub' ? (location.locator.href ?? null) : null
  scheduleSave(location)
}

function handlePdfLocation(location: ReaderLocation) {
  const nextPage = location.locator.type === 'pdf' ? location.locator.page : 1

  if (nextPage !== pdfPage.value && selection.value?.locator?.type === 'pdf') {
    selection.value = null
  }

  pdfPage.value = nextPage
  pdfPageInput.value = String(pdfPage.value)
  percentage.value = location.percentage
  scheduleSave(location)
}

function toggleReadingRuler() {
  updatePreferences({ readingRuler: !preferences.value.readingRuler })
}

function handleReaderPointerMove() {
  markPointerActive()
}

function handleReaderPointerLeave() {
  resetCursorIdle()

  if (companion && companionDimOnLeave.value) companionDimmed.value = true
}

function handleReaderPointerEnter() {
  if (companion) companionDimmed.value = false
}

function highlightFill(name: string | null): string {
  const fallback = readerPalette.value.highlight.yellow
  return readerPalette.value.highlight[name as HighlightColorName] ?? fallback
}

function bookmarkLabel(): string {
  if (mode.value === 'text') {
    return textChapters.value[textChapterIndex.value]?.title ?? '当前阅读位置'
  }

  if (mode.value === 'pdf') {
    return pdfPageCount.value > 0 ? `第 ${pdfPage.value} / ${pdfPageCount.value} 页` : '当前页'
  }

  const href = currentHref.value

  if (!href) return '当前阅读位置'

  const target = href.split('#')[0]
  const item = toc.value.find((entry) => entry.href === href || entry.href.split('#')[0] === target)

  return item?.label ?? href.split('/').pop() ?? '当前阅读位置'
}

async function highlightSelection() {
  await addHighlight(selectionColor.value)
}

async function annotateSelection() {
  const saved = await addHighlight(selectionColor.value)

  if (saved) {
    openHighlightById(saved.id)
  }
}

function openReaderNoteComposer() {
  const selected = selection.value

  if (!selected) return

  const locator = selectionLocator(selected)

  if (!locator) return

  noteComposer.open = true
  noteComposer.editingId = null
  noteComposer.quote = selected.text.slice(0, 2_000)
  noteComposer.content = ''
  noteComposer.locatorJson = JSON.stringify(locator)
  noteComposer.rect = selected.rect
  selection.value = null
  adapter.clearSelection()
  window.getSelection()?.removeAllRanges()
}

async function createExcerptFromSelection() {
  const selected = selection.value

  if (!selected || excerptBusy.value) return

  const locator = selectionLocator(selected)

  if (!locator) return

  await createExcerpt(selected.text, JSON.stringify(locator))
}

function locateCurrentChapter() {
  sidebarTab.value = 'toc'
}

const { commands: readerCommands } = useReaderCommands({
  state: {
    readerSettingsOpen,
    chapterRulesOpen,
    moreMenuOpen,
    pdfInfoOpen,
    termHighlightsOpen,
    selection,
    mode,
    preferences,
    companion,
    detached,
    rsvpActive,
    paragraphMode,
    autoScrollActive,
    autoScrollPaused,
    canAutoScroll,
    companionAlwaysOnTop,
    companionSkipTaskbar,
    companionDimOnLeave,
  },
  actions: {
    nextPage,
    prevPage,
    toggleSidebar: () => toggleSidebar(),
    toggleReaderSettings,
    toggleSearch,
    toggleReadingRuler,
    toggleFullscreen: () => {
      void toggleFullscreen()
    },
    zoomPdf,
    updatePreferences,
    rotatePdf,
    openPdfInfo,
    openTermHighlights,
    toggleChromePin,
    exitRsvp,
    startRsvp: () => {
      void startRsvp()
    },
    toggleParagraphMode: () => {
      void toggleParagraphMode()
    },
    exitParagraphMode,
    startAutoScroll,
    toggleAutoScroll,
    openChapterRules: () => {
      chapterRulesOpen.value = true
    },
    toggleCompanionAlwaysOnTop,
    toggleCompanionSkipTaskbar,
    toggleCompanionDimOnLeave,
    openCompanion: () => {
      void openCompanion()
    },
    openDetachedWindow: () => {
      void openDetachedWindow()
    },
    dockToMainWindow: () => {
      void dockToMainWindow()
    },
    closeTopLayer,
  },
})

const { moreMenuItems, onMoreSelect } = useReaderCommandBridge({
  commands: readerCommands,
  sidebarOpen,
  readerSettingsOpen,
  searchOpen,
  readingRuler: computed(() => preferences.value.readingRuler),
  fullscreen,
  chromePinned: computed(() => preferences.value.chromePinned),
  closeMenu: () => {
    moreMenuOpen.value = false
  },
})

watch(
  pdfHighlightOverlays,
  (items) => {
    pdfAdapter.setHighlights(items)
  },
  { deep: true },
)

watch(
  () => preferences.value.pdfZoom,
  (zoom) => {
    if (mode.value === 'pdf') {
      pdfAdapter.setZoom(zoom)
    }
  },
)

useReaderEffects({
  state: {
    preferences,
    mode,
    rsvpActive,
    paragraphMode,
    termHighlights,
    contentColorSettings,
    textParagraphs,
    textChapterIndex,
    effectiveTheme,
    chapterRules,
    readerContentStyle,
    readerPalette,
    readerSettingsOpen,
    sidebarOpen,
    chapterRulesOpen,
    moreMenuOpen,
    pdfInfoOpen,
    termHighlightsOpen,
    searchOpen,
    chromeVisible,
  },
  actions: {
    exitRsvp,
    exitParagraphMode,
    setEpubFlow: (flow) => adapter.setFlow(flow),
    setPdfRotation: (rotation) => pdfAdapter.setRotation(rotation),
    setReaderStyle: (style) => adapter.setReaderStyle(style),
    renderHighlights,
    applyTermColoring,
    applyTextChapters,
    hasOpenPanel,
    revealChrome,
    scheduleChromeHide,
    refreshMask,
    showNotice,
  },
})

onMounted(() => {
  void openReader()
  void loadBackground(bookId.value)
  void syncFullscreen()

  void restoreAndTrackBounds()
  applyCompanionFlags()

  if (!companion && !preferences.value.chromePinned) {
    scheduleChromeHide(3000)
  }
  document.addEventListener('fullscreenchange', onFullscreenChange)
  document.addEventListener('visibilitychange', onReadingVisibilityChange)
  window.addEventListener('ripple-reader-pointermove', markPointerActive)
  window.addEventListener('ripple-reader-pointerleave', resetCursorIdle)
  window.addEventListener('ripple-reader-pointerdown', pauseAutoScrollOnInteraction)
  window.addEventListener('ripple-reader-wheel', pauseAutoScrollOnInteraction)
  window.addEventListener('resize', clampRuler)
  adapter.setWheelInterceptor((event) => {
    if (!preferences.value.readingRuler || preferences.value.readerFlow !== 'scrolled') {
      return false
    }

    const element = adapter.scrollElement()

    return element ? handleRulerWheel(element, event) : false
  })
  if (preferences.value.readingRuler) void nextTick(centerRuler)
})

onUnmounted(() => {
  cleanupChrome()
  cleanupCursor()
  resetTextWheelAccumulator()
  clearRsvpTimer()
  cleanupWindow()
  readerStore.reset()
  cleanupNotice()
  stopReadingSession()
  document.removeEventListener('fullscreenchange', onFullscreenChange)
  document.removeEventListener('visibilitychange', onReadingVisibilityChange)
  window.removeEventListener('ripple-reader-pointermove', markPointerActive)
  window.removeEventListener('ripple-reader-pointerleave', resetCursorIdle)
  window.removeEventListener('ripple-reader-pointerdown', pauseAutoScrollOnInteraction)
  window.removeEventListener('ripple-reader-wheel', pauseAutoScrollOnInteraction)
  window.removeEventListener('resize', clampRuler)
  adapter.setWheelInterceptor(null)
  resetRulerWheelState()

  if (isTauriRuntime()) {
    void getCurrentWindow()
      .setFullscreen(false)
      .catch(() => {})
  } else if (document.fullscreenElement) {
    void document.exitFullscreen().catch(() => {})
  }

  flushProgress()
  destroyEngine()
})
</script>

<template>
  <section
    ref="pageRef"
    class="reader-page relative flex h-full min-h-0 flex-col overflow-hidden bg-canvas text-ink"
    :class="{ 'cursor-none': preferences.autoHideCursor && cursorIdle }"
    :style="readerThemeVars"
    @pointermove="handleReaderPointerMove"
    @pointerenter="handleReaderPointerEnter"
    @pointerleave="handleReaderPointerLeave"
  >
    <div
      v-if="backgroundActive && backgroundLayerStyle"
      class="reader-background-layer pointer-events-none absolute inset-0"
      :style="backgroundLayerStyle"
      aria-hidden="true"
    ></div>

    <div
      v-if="companion && companionDimOnLeave"
      data-companion-dim
      class="pointer-events-none absolute inset-0 z-[5] bg-canvas/75 transition-opacity duration-200"
      :class="companionDimmed ? 'opacity-100' : 'opacity-0'"
      aria-hidden="true"
    ></div>

    <ReaderRulerOverlay
      :enabled="preferences.readingRuler"
      :mode="mode"
      :ruler-top="rulerTop"
      :ruler-height="rulerHeight"
      :dim-opacity="preferences.rulerDimOpacity"
      :transition-enabled="preferences.rulerTransitionEnabled"
      :companion="companion"
      :chrome-visible="chromeVisible"
      :chrome-pinned="preferences.chromePinned"
      @reveal="revealChrome"
    />

    <ReaderHeader
      :companion="companion"
      :detached="detached"
      :loading="loading"
      :chrome-visible="chromeVisible"
      :title="detail?.title ?? ''"
      :content-color-enabled="contentColorSettings.enabled"
      :chrome-pinned="preferences.chromePinned"
      @chrome-enter="onChromeEnter"
      @chrome-leave="onChromeLeave"
      @reveal="revealChrome()"
      @drag="onCompanionHeaderPointerDown"
      @settings="toggleReaderSettings"
      @more="toggleMoreMenu"
      @dock="dockToMainWindow"
      @sidebar="toggleSidebar()"
      @search="toggleSearch"
      @coloring="toggleContentColoring"
      @pin="toggleChromePin"
    />

    <ReaderMoreMenu
      v-if="moreMenuOpen"
      :items="moreMenuItems"
      @select="onMoreSelect"
      @close="moreMenuOpen = false"
    />

    <ReaderSearchPanel
      v-if="searchOpen"
      :query="searchQuery"
      :matches="searchMatches"
      :active-index="searchActiveIndex"
      :busy="searchBusy"
      :error="searchError"
      @update:query="searchQuery = $event"
      @select="selectSearchMatch"
      @next="nextSearchMatch"
      @prev="prevSearchMatch"
      @close="closeSearch"
    />

    <ReaderSidebar
      v-if="sidebarOpen"
      :tab="sidebarTab"
      :toc-items="tocItems"
      :active-toc-id="activeTocId"
      :bookmarks="bookmarks"
      :highlight-groups="highlightGroups"
      :excerpt-items="excerptItems"
      :reader-notes="readerNotes"
      :reader-note-groups="readerNoteGroups"
      :reader-note-busy="readerNoteBusy"
      :reader-note-error="readerNoteError"
      :editing-reader-note-id="editingReaderNoteId"
      :reader-note-draft="readerNoteDraft"
      :term-groups="termHighlights"
      :content-color-enabled="contentColorSettings.enabled"
      :term-busy="termGroupBusy"
      :term-error="termGroupError"
      :term-notice="termGroupNotice"
      :highlight-colors="readerHighlights"
      :bookmark-busy="bookmarkBusy"
      :can-bookmark="hasLocation"
      :highlight-busy="highlightBusy"
      :excerpt-busy="excerptBusy"
      :bookmark-error="bookmarkError"
      :highlight-error="highlightError"
      :excerpt-error="excerptError"
      :editing-highlight-id="editingHighlightId"
      :annotation-draft="annotationDraft"
      :editing-excerpt-id="editingExcerptId"
      :excerpt-note-draft="excerptNoteDraft"
      :style="panelInsetStyle"
      @update:tab="sidebarTab = $event"
      @close="sidebarOpen = false"
      @select-toc="goTo"
      @locate-current="locateCurrentChapter"
      @add-bookmark="addBookmark"
      @select-bookmark="openBookmark"
      @delete-bookmark="removeBookmark"
      @select-highlight="selectHighlight"
      @delete-highlight="removeHighlight"
      @select-excerpt="selectExcerpt"
      @delete-excerpt="deleteExcerptItem"
      @update:annotation-draft="annotationDraft = $event"
      @update:excerpt-note-draft="excerptNoteDraft = $event"
      @update:reader-note-draft="readerNoteDraft = $event"
      @save-annotation="saveAnnotation"
      @save-excerpt-note="saveExcerptNote"
      @select-reader-note="selectReaderNote"
      @edit-reader-note="editReaderNote"
      @delete-reader-note="deleteReaderNoteItem"
      @save-reader-note="saveReaderNote"
      @create-term-group="openCreateTermGroup"
      @edit-term-group="openEditTermGroup"
      @delete-term-group="deleteTermGroup"
      @select-term-group="locateTermGroup"
      @merge-term-groups="mergeTermGroups"
      @import-term-groups="importTermGroups"
      @export-term-groups="exportTermGroups"
      @toggle-content-color="toggleContentColoring"
      @remove-annotation="removeAnnotation"
      @update-highlight-color="changeHighlightColor"
    />

    <div
      class="relative min-h-0 flex-1 transition-[padding-left] duration-300"
      :class="sidebarOpen ? 'pl-80' : ''"
    >
      <ReaderViewport
      :mode="mode"
      :hide-scrollbar="preferences.hideScrollbar"
      :background-active="backgroundActive"
      :sticky-chapter-title="preferences.stickyChapterTitle"
      :reading-ruler="preferences.readingRuler"
      :ruler-dim-sticky-title="preferences.rulerDimStickyTitle"
      :ruler-dim-opacity="preferences.rulerDimOpacity"
      :ruler-transition-enabled="preferences.rulerTransitionEnabled"
      :page-width="preferences.pageWidth"
      :horizontal-inset="preferences.horizontalInset"
      :paragraph-spacing="preferences.paragraphSpacing"
      :first-line-indent="preferences.firstLineIndent"
      :chrome-top-inset="chromeTopInset"
      :chapter-title="textChapters[textChapterIndex]?.title ?? ''"
      :paragraphs="textParagraphs"
      :text-viewer-style="textViewerStyle"
      :text-ruler-mask-style="textRulerMaskStyle"
      :reader-text-style="readerTextStyle"
      :pdf-viewer-style="pdfViewerStyle"
      :highlight-fill="highlightFill"
      :set-viewer="(el) => (viewer = el)"
      :set-pdf-viewer="(el) => (pdfViewer = el)"
      :set-text-viewer="(el) => (textViewer = el)"
      :on-text-scroll="onTextScroll"
      :on-text-wheel="onTextViewerWheel"
      :on-pause-auto-scroll="pauseAutoScrollOnInteraction"
      :on-capture-text-selection="captureTextSelection"
      :on-pdf-scroll="onPdfScroll"
      :on-pdf-wheel="onPdfViewerWheel"
      :on-capture-pdf-selection="capturePdfSelection"
    />

      <ReaderSettingsPanel
        v-if="readerSettingsOpen"
        :model-value="preferences"
        :theme-side="readerThemeSide"
        :fullscreen="fullscreen"
        :can-edit-chapter-rules="mode === 'text'"
        :style="panelInsetStyle"
        @update:model-value="updatePreferences"
        @close="readerSettingsOpen = false"
        @reset="resetPreferences"
        @open-chapter-rules="chapterRulesOpen = true"
        @toggle-fullscreen="toggleFullscreen"
      />

      <ReaderChapterRulesPanel v-if="chapterRulesOpen" @close="chapterRulesOpen = false" />

      <ReaderPdfInfoPanel
        v-if="pdfInfoOpen && mode === 'pdf'"
        :title="detail?.title ?? 'PDF'"
        :file-name="activeFile?.originalFilename ?? ''"
        :page-count="pdfPageCount"
        :file-size="activeFile?.fileSize ?? 0"
        :metadata="pdfMetadata"
        @close="pdfInfoOpen = false"
      />

      <ReaderTermHighlightPanel
        v-if="termHighlightsOpen && mode"
        :key="termInitialTerms"
        :initial-terms="termInitialTerms"
        :settings="contentColorSettings"
        @close="termHighlightsOpen = false"
        @change="onTermHighlightsChanged"
        @settings-change="onContentColorSettingsChanged"
      />

      <TermHighlightEditDialog
        v-if="termEditOpen && mode"
        :key="termEditGroup?.id ?? termEditInitialTerms"
        :group="termEditGroup"
        :initial-terms="termEditInitialTerms"
        @close="termEditOpen = false"
        @saved="onTermGroupSaved"
        @split="splitTermGroup"
      />

      <ReaderNoteComposer
        v-if="noteComposer.open"
        :quote="noteComposer.quote"
        :content="noteComposer.content"
        :busy="readerNoteBusy"
        :error="readerNoteError"
        :rect="noteComposer.rect"
        @save="saveReaderNoteFromComposer"
        @cancel="noteComposer.open = false"
      />

      <ReaderSelectionToolbar
        v-if="selection"
        :selection="selection"
        :colors="readerHighlights"
        :selected-color="selectionColor"
        :busy="highlightBusy || excerptBusy"
        :actions="preferences.selectionActions"
        @copy="copySelection"
        @search="searchSelection"
        @citation="copyCitation"
        @select-color="selectionColor = $event as HighlightColorName"
        @highlight="highlightSelection"
        @excerpt="createExcerptFromSelection"
        @annotate="annotateSelection"
        @note="openReaderNoteComposer"
        @color-term="openTermHighlightsFromSelection"
        @cancel="cancelSelection"
      />

      <div
        v-if="loading"
        class="absolute inset-0 flex items-center justify-center bg-canvas/85 text-sm text-ink/50"
      >
        正在打开…
      </div>

      <div
        v-if="error"
        class="absolute inset-0 flex flex-col items-center justify-center gap-3 bg-canvas/95 px-8 text-center"
      >
        <p class="text-sm text-danger">{{ error }}</p>
        <RouterLink to="/library" class="text-sm text-accent underline">返回书库</RouterLink>
      </div>
    </div>

    <div
      v-if="!companion && !preferences.chromePinned"
      class="absolute inset-x-0 bottom-0 z-20 h-3"
      aria-hidden="true"
      @mouseenter="revealChrome(1200)"
    ></div>

    <ReaderFooter
      v-model:pdf-page-input="pdfPageInput"
      :companion="companion"
      :chrome-visible="chromeVisible"
      :loading="loading"
      :mode="mode"
      :pdf-page-count="pdfPageCount"
      :current-label="currentLabel"
      :text-word-count="textWordCount"
      :file-size="activeFile?.fileSize ?? null"
      :pdf-zoom-label="pdfZoomLabel"
      :percent-label="percentLabel"
      :mode-label="modeLabel"
      @prev="prevPage"
      @next="nextPage"
      @commit-page="commitPdfPage"
      @zoom-in="zoomPdf(1)"
      @zoom-out="zoomPdf(-1)"
      @chrome-enter="onChromeEnter"
      @chrome-leave="onChromeLeave"
      @reveal="revealChrome()"
    />

    <ReaderParagraphBar
      v-if="paragraphMode"
      :text="currentParagraph?.text ?? ''"
      :index="paragraphIndex"
      :total="paragraphTotal"
      :loading="paragraphLoading"
      @prev="prevParagraph"
      @next="nextParagraph"
      @close="exitParagraphMode"
    />

    <ReaderAutoScrollBar
      v-if="autoScrollActive"
      :paused="autoScrollPaused"
      :speed="autoScrollSpeed"
      @toggle="toggleAutoScroll"
      @slower="adjustAutoScrollSpeed(-1)"
      @faster="adjustAutoScrollSpeed(1)"
      @stop="stopAutoScroll"
    />

    <ReaderRsvpOverlay
      v-if="rsvpActive"
      :word="rsvpCurrentWord"
      :words="rsvpWords"
      :text="rsvpText"
      :index="rsvpIndex"
      :total="rsvpTotal"
      :wpm="preferences.rsvpWpm"
      :font-size="preferences.rsvpFontSize"
      :punctuation-pause="preferences.rsvpPunctuationPause"
      :paused="rsvpPaused"
      :loading="rsvpLoading"
      :label="rsvpLabel"
      :chapters="rsvpChapters"
      :chapter-index="rsvpChapter"
      @toggle="toggleRsvpPause"
      @close="exitRsvp()"
      @seek="seekRsvp"
      @set-wpm="setRsvpWpm"
      @set-font-size="setRsvpFontSize"
      @set-punctuation-pause="setRsvpPunctuationPause"
      @select-chapter="selectRsvpChapter"
    />

    <div
      v-if="notice"
      class="pointer-events-none fixed left-1/2 top-14 z-50 -translate-x-1/2 rounded-md border border-line bg-canvas px-3 py-1.5 text-xs text-ink shadow-lg"
      role="status"
    >
      {{ notice }}
    </div>
  </section>
</template>

<style scoped>
.reader-page ::selection {
  background: var(--ripple-reader-selection);
  color: inherit;
}
</style>
