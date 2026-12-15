<script setup lang="ts">
import { computed, onUnmounted, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import { useAppTitle } from '@/app/composables/useAppTitle'
import { useReaderWindow } from '@/features/reader/composables/useReaderWindow'
import { useReaderLocatorBridge } from '@/features/reader/composables/useReaderLocatorBridge'
import { useReaderStoreSync } from '@/features/reader/composables/useReaderStoreSync'
import { useReaderPdfEffects } from '@/features/reader/composables/useReaderPdfEffects'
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
import { useReaderMarkdownBlocks } from '@/features/reader/composables/useReaderMarkdownBlocks'
import { useReaderViewMeta } from '@/features/reader/composables/useReaderViewMeta'
import { useReaderEffects } from '@/features/reader/composables/useReaderEffects'
import { useReaderCursor } from '@/features/reader/composables/useReaderCursor'
import { useReaderPageActions } from '@/features/reader/composables/useReaderPageActions'
import { useReaderLifecycle } from '@/features/reader/composables/useReaderLifecycle'
import { useReaderBookSwitch } from '@/features/reader/composables/useReaderBookSwitch'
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
import ReaderStatusOverlay from '@/features/reader/components/ReaderStatusOverlay.vue'
import { useReaderRsvp } from '@/features/reader/composables/useReaderRsvp'
import ReaderChapterRulesPanel from '@/features/reader/components/ReaderChapterRulesPanel.vue'
import ReaderPdfInfoPanel from '@/features/reader/components/ReaderPdfInfoPanel.vue'
import ReaderTermHighlightPanel from '@/features/reader/components/ReaderTermHighlightPanel.vue'
import TermHighlightEditDialog from '@/features/reader/components/TermHighlightEditDialog.vue'
import ReaderNoteComposer from '@/features/reader/components/ReaderNoteComposer.vue'
import ReaderMoreMenu from '@/features/reader/components/ReaderMoreMenu.vue'
import ReaderSearchPanel from '@/features/reader/components/ReaderSearchPanel.vue'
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
import { useReaderTextSearchState } from '@/features/reader/composables/useReaderTextSearchState'
import { useReaderSelectionCompose } from '@/features/reader/composables/useReaderSelectionCompose'
import type { TextChapter } from '@/features/reader/services/textReader'
import type { HighlightColorName } from '@/theme/highlightColors'
import { useAppearance } from '@/theme/useAppearance'

const route = useRoute()
const bookId = computed(() => String(route.params.id ?? ''))
const detached = isDetachedReaderWindow()
const companion = isCompanionWindow()
const readerSidebarWidth = ref(320)
// 主窗口有自绘标题栏；独立窗、伴读窗和浏览器调试模式没有，书名仍显示在阅读器顶栏。
const usesAppTitleBar = !detached && isTauriRuntime()
const appTitle = useAppTitle()
const windowBoundsKey = companion ? 'companion' : bookId.value

const mode = ref<'epub' | 'text' | 'pdf' | null>(null)
const toc = ref<ReaderTocItem[]>([])
const viewer = ref<HTMLDivElement | null>(null)
const pageRef = ref<HTMLElement | null>(null)
const textViewer = ref<HTMLDivElement | null>(null)
const pdfViewer = ref<HTMLDivElement | null>(null)
const textChapters = ref<TextChapter[]>([])
const textSource = ref('')
const textFormat = ref<'txt' | 'md'>('txt')
const textChapterIndex = ref(0)
const textPercent = ref(0)
const pdfPage = ref(1)
const pdfPageCount = ref(0)
const pdfOutline = ref<ReaderTocItem[]>([])
const pdfPageInput = ref('1')
const pdfMetadata = ref<PdfMetadata | null>(null)
const selectionColor = ref<HighlightColorName>('yellow')
const { showNotice, cleanup: cleanupNotice } = useReaderNotice()

let locatorBridge: ReturnType<typeof useReaderLocatorBridge> | null = null

async function applyLocator(locator: ReaderLocator) {
  await locatorBridge?.applyLocator(locator)
}

function handleEpubLocation(location: ReaderLocation) {
  locatorBridge?.handleEpubLocation(location)
}

function handlePdfLocation(location: ReaderLocation) {
  locatorBridge?.handlePdfLocation(location)
}

function highlightFill(name: string | null): string {
  return locatorBridge?.highlightFill(name) ?? ''
}

const { effectiveTheme, currentSkin, appearanceScrim } = useAppearance()
const appearanceBackgroundUrl = computed(() => currentSkin.value.image ?? null)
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
  appearanceBackgroundUrl: appearanceBackgroundUrl,
  appearanceScrim,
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
  onPdfWheelPaging: (event) => onPdfWheelPaging(event),
})

const { chapterRules, chapterRulesOpen, applyTextChapters } = useReaderChapterRules({
  textSource,
  textFormat,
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
  mode,
  textChapters,
  textChapterIndex,
  pdfPage,
  pdfPageCount,
  currentHref: () => currentHref.value,
  toc,
  currentLocator: () => lastLocation.value?.locator ?? null,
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
  cancelEdit: cancelReaderNoteEdit,
  save: saveReaderNote,
  remove: deleteReaderNoteItem,
  lastCreatedId: lastCreatedReaderNoteId,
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
  edit: editExcerpt,
  cancelEdit: cancelExcerptEdit,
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
  textFormat,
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
  onPdfWheelPaging,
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

locatorBridge = useReaderLocatorBridge({
  mode,
  textViewer,
  pdfPage,
  pdfPageCount,
  pdfPageInput,
  percentage,
  currentHref,
  selection,
  getAdapter: () => adapter,
  getPdfAdapter: () => pdfAdapter,
  getPalette: () => readerPalette.value,
  setTextChapter: (chapter, offset) => setTextChapter(chapter, offset),
  updateTextProgress: () => updateTextProgress(),
  scheduleSave: (location) => scheduleSave(location),
  routeQueryLocator: () => route.query.locator,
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
  edit: editHighlight,
  cancelEdit: cancelAnnotationEdit,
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
  colorSource: pageRef,
  selection,
  openPanel: openTermHighlightsPanel,
  openFromSelection: openTermHighlightsFromSelectionState,
  cancelSelection,
  closeMoreMenu: () => {
    moreMenuOpen.value = false
  },
  setPdfContentColors: (groups, settings, colorSource) =>
    pdfAdapter.setContentColors(groups, settings, colorSource),
  setEpubContentColors: (groups, settings, colorSource) =>
    adapter.setContentColors(groups, settings, colorSource),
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

// 主窗口沿用写作页的自绘标题栏：书名居中显示，阅读器顶栏不再重复。
const windowTitle = computed(() =>
  usesAppTitleBar ? (detail.value?.title ?? '') : '',
)

watch(
  windowTitle,
  (value) => {
    appTitle.value = value
  },
  { immediate: true },
)

onUnmounted(() => {
  if (appTitle.value === windowTitle.value) appTitle.value = ''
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
const { currentTextHighlights, textSearchRange } = useReaderTextSearchState({
  mode,
  highlights,
  textChapterIndex,
  searchMatches,
  searchActiveIndex,
})

const { textParagraphs } = useReaderTextSegments({
  currentTextChapter,
  currentTextHighlights,
  textSearchRange,
})

const isMarkdownBook = computed(() => textFormat.value === 'md' && mode.value === 'text')

const { markdownBlocks } = useReaderMarkdownBlocks({
  currentTextChapter,
  currentTextHighlights,
  textSearchRange,
  enabled: isMarkdownBook,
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
  locateCurrentChapter,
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
  displayPercent,
  percentLabel,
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
  textPercent,
  percentage,
  preferences,
  companion,
  chromeVisible,
  highlights,
  textParagraphs,
  paragraphItems,
  paragraphIndex,
  highlightFill,
})

const { resetReaderStore } = useReaderStoreSync({
  bookId,
  bookTitle: () => detail.value?.title ?? '',
  mode,
  percentage: displayPercent,
  label: currentLabel,
  loading,
  error,
})

const { locatorLabel, highlightGroups, excerptItems, readerNoteGroups } = useReaderLists({
  textChapters,
  toc,
  highlights,
  excerpts,
  readerNotes,
})

useReaderBookSwitch({
  bookId,
  preferences,
  state: {
    mode,
    selection,
    toc,
    pdfOutline,
    pdfPage,
    pdfPageCount,
    pdfPageInput,
    pdfMetadata,
    pdfInfoOpen,
    termHighlights,
    termHighlightsOpen,
    termInitialTerms,
    textSource,
    textChapters,
    textChapterIndex,
    editingReaderNoteId,
    readerNoteDraft,
    noteComposer,
    editingHighlightId,
    annotationDraft,
    editingExcerptId,
    excerptNoteDraft,
    detail,
    activeFile,
  },
  actions: {
    exitRsvp,
    exitParagraphMode,
    stopReadingSession,
    closeSearch,
    resetRulerWheelState,
    centerRuler,
    flushProgress,
    destroyEngine,
    resetProgress,
    resetBookmarks,
    resetHighlights,
    resetExcerpts,
    resetReaderNotes,
    loadBackground,
    openReader,
  },
})

const {
  zoomPdf,
  rotatePdf,
  commitPdfPage,
  toggleReadingRuler,
  handleReaderPointerMove,
  handleReaderPointerLeave,
  handleReaderPointerEnter,
} = useReaderPageActions({
  preferences,
  pdfPage,
  pdfPageCount,
  pdfPageInput,
  updatePreferences,
  goToPdfPage: (page) => pdfAdapter.goToPage(page),
  companion,
  companionDimOnLeave,
  companionDimmed,
  markPointerActive,
  resetCursorIdle,
})

async function highlightSelection() {
  await addHighlight(selectionColor.value)
}

async function annotateSelection() {
  const saved = await addHighlight(selectionColor.value)

  if (saved) {
    openHighlightById(saved.id)
  }
}

const { openReaderNoteComposer, createExcerptFromSelection } = useReaderSelectionCompose({
  selection,
  selectionLocator,
  excerptBusy,
  noteComposer,
  clearSelection: () => {
    selection.value = null
    adapter.clearSelection()
    window.getSelection()?.removeAllRanges()
  },
  createExcerpt,
})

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

const { moreMenuSections, onMoreSelect } = useReaderCommandBridge({
  commands: readerCommands,
  companion,
  sidebarOpen,
  searchOpen,
  fullscreen,
  closeMenu: () => {
    moreMenuOpen.value = false
  },
})

useReaderPdfEffects({
  pdfHighlightOverlays,
  preferences,
  mode,
  getPdfAdapter: () => pdfAdapter,
})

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
    setEpubSpread: (spread) => adapter.setSpread(spread),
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

useReaderLifecycle({
  bookId,
  companion,
  preferences,
  openReader,
  loadBackground,
  syncFullscreen,
  restoreAndTrackBounds,
  applyCompanionFlags,
  scheduleChromeHide,
  onFullscreenChange,
  onReadingVisibilityChange,
  markPointerActive,
  resetCursorIdle,
  pauseAutoScrollOnInteraction,
  clampRuler,
  handleRulerWheel,
  centerRuler,
  setWheelInterceptor: (handler) => adapter.setWheelInterceptor(handler),
  scrollElement: () => adapter.scrollElement(),
  cleanup: () => {
    cleanupChrome()
    cleanupCursor()
    cleanupWindow()
    cleanupNotice()
  },
  resetReaderStore,
  stopReadingSession,
  resetRulerWheelState,
  resetTextWheel: resetTextWheelAccumulator,
  clearRsvpTimer,
  flushProgress,
  destroyEngine,
})

</script>

<template>
  <section
    ref="pageRef"
    class="reader-page relative flex h-full min-h-0 flex-col overflow-hidden bg-canvas text-ink"
    :class="{ 'cursor-none': preferences.autoHideCursor && cursorIdle }"
    :data-reader-theme="readerThemeSide"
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
      class="pointer-events-none absolute inset-0 z-5 bg-canvas/75 transition-opacity duration-200"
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
      :chrome-pinned="preferences.chromePinned"
      @reveal="revealChrome"
    />

    <ReaderHeader
      :companion="companion"
      :detached="detached"
      :loading="loading"
      :chrome-visible="chromeVisible"
      :title="detail?.title ?? ''"
      :show-title="!usesAppTitleBar"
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
      :sections="moreMenuSections"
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
      :reveal-reader-note-id="lastCreatedReaderNoteId"
      :style="panelInsetStyle"
      @resize="readerSidebarWidth = $event"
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
      @edit-highlight="editHighlight"
      @cancel-annotation-edit="cancelAnnotationEdit"
      @save-excerpt-note="saveExcerptNote"
      @edit-excerpt="editExcerpt"
      @cancel-excerpt-note="cancelExcerptEdit"
      @select-reader-note="selectReaderNote"
      @edit-reader-note="editReaderNote"
      @cancel-reader-note-edit="cancelReaderNoteEdit"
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
      :style="{ paddingLeft: sidebarOpen ? `${readerSidebarWidth}px` : '0px' }"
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
      :markdown="isMarkdownBook"
      :markdown-blocks="markdownBlocks"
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
        :can-edit-chapter-rules="mode === 'text' && textFormat === 'txt'"
        :mode="mode"
        :style="panelInsetStyle"
        @update:model-value="updatePreferences"
        @close="readerSettingsOpen = false"
        @reset="resetPreferences"
        @open-chapter-rules="chapterRulesOpen = true"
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

      <ReaderStatusOverlay :loading="loading" :error="error" />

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

  </section>
</template>

<style scoped>
.reader-page ::selection {
  background: var(--ripple-reader-selection);
  color: inherit;
}
</style>
