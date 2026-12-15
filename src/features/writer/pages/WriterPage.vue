<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { onBeforeRouteLeave, useRoute, useRouter } from 'vue-router'

import { useAppTitle } from '@/app/composables/useAppTitle'
import { notify } from '@/composables/useNotice'
import ErrorBanner from '@/components/ui/ErrorBanner.vue'
import TextPromptDialog from '@/components/ui/TextPromptDialog.vue'
import ChapterExportDialog from '@/features/writer/components/ChapterExportDialog.vue'
import ChapterHistoryDialog from '@/features/writer/components/ChapterHistoryDialog.vue'
import ChapterMergeExportDialog from '@/features/writer/components/ChapterMergeExportDialog.vue'
import FindReplacePanel from '@/features/writer/components/FindReplacePanel.vue'
import WorkSearchPanel from '@/features/writer/components/WorkSearchPanel.vue'
import WriterDailyGoalCard from '@/features/writer/components/WriterDailyGoalCard.vue'
import WriterDailyGoalDialog from '@/features/writer/components/WriterDailyGoalDialog.vue'
import WriterCharacterPanel from '@/features/writer/components/WriterCharacterPanel.vue'
import WriterEditor from '@/features/writer/components/WriterEditor.vue'
import WriterEditorContextMenu from '@/features/writer/components/WriterEditorContextMenu.vue'
import WriterEditorEmptyState from '@/features/writer/components/WriterEditorEmptyState.vue'
import WriterForeshadowPanel from '@/features/writer/components/WriterForeshadowPanel.vue'
import WriterFolderPicker from '@/features/writer/components/WriterFolderPicker.vue'
import WriterImportOverlay from '@/features/writer/components/WriterImportOverlay.vue'
import WriterNavButton from '@/features/writer/components/WriterNavButton.vue'
import WriterOutlinePanel from '@/features/writer/components/WriterOutlinePanel.vue'
import WriterSettingsPanel, {
  type WriterSettingsTab,
} from '@/features/writer/components/WriterSettingsPanel.vue'
import WriterSensitiveWordsDialog from '@/features/writer/components/WriterSensitiveWordsDialog.vue'
import WriterSidebar from '@/features/writer/components/WriterSidebar.vue'
import WriterStatusBar from '@/features/writer/components/WriterStatusBar.vue'
import WriterToolbar from '@/features/writer/components/WriterToolbar.vue'
import WriterTrashDialog from '@/features/writer/components/WriterTrashDialog.vue'
import WriterTypingEffects from '@/features/writer/components/WriterTypingEffects.vue'
import { useWriterAutoSave } from '@/features/writer/composables/useWriterAutoSave'
import { useWriterCharacterHighlights } from '@/features/writer/composables/useWriterCharacterHighlights'
import { useWriterDailyGoalPanel } from '@/features/writer/composables/useWriterDailyGoalPanel'
import { useWriterFeedbackController } from '@/features/writer/composables/useWriterFeedbackController'
import { useWriterFonts } from '@/features/writer/composables/useWriterFonts'
import { useWriterForeshadowMenu } from '@/features/writer/composables/useWriterForeshadowMenu'
import { useWriterSensitiveCheck } from '@/features/writer/composables/useWriterSensitiveCheck'
import { useWriterTrash } from '@/features/writer/composables/useWriterTrash'
import { useWriterTypography } from '@/features/writer/composables/useWriterTypography'
import { useWriterViewSettings } from '@/features/writer/composables/useWriterViewSettings'
import WriterBackgroundLayer from '@/features/writer/components/WriterBackgroundLayer.vue'
import { useWriterAppearance } from '@/features/writer/composables/useWriterAppearance'
import { useWriterSessionStats } from '@/features/writer/composables/useWriterSessionStats'
import {
  useWriterWorkspace,
  type FolderScope,
} from '@/features/writer/composables/useWriterWorkspace'
import { uploadDocumentAsset } from '@/features/writer/services/documentAssets'
import {
  createDocument,
  getDocument,
  getDocumentWordTotal,
} from '@/features/writer/services/documents'
import { snapshotDocument } from '@/features/writer/services/documentSnapshots'
import { loadChapterSnapshotPreferences } from '@/features/settings/services/backupPreferences'
import { useChapterExport } from '@/features/writer/composables/useChapterExport'
import { useAppendImport } from '@/features/writer/composables/useAppendImport'
import { useMergeExport } from '@/features/writer/composables/useMergeExport'
import { useWriterLastDocument } from '@/features/writer/composables/useWriterLastDocument'
import { listWriterWorks } from '@/features/writer/services/writerWorks'
import {
  createDocumentVersion,
  getDocumentVersion,
  listDocumentVersions,
  restoreDocumentVersion,
} from '@/features/writer/services/documentVersions'
import type { EditorAdapter } from '@/features/writer/services/editor/editorAdapter'
import { countWords, documentTextFromJson } from '@/features/writer/services/wordCount'
import { open } from '@/platform/dialog'
import { getCurrentWindow } from '@/platform/window'
import { toIpcError } from '@/services/ipc/invoke'
import type {
  DocumentDetail,
  DocumentSummary,
  DocumentVersionDetail,
  DocumentVersionSummary,
  ForeshadowLocator,
} from '@/types/app'

const route = useRoute()
const router = useRouter()
const routeWorkId = route.params.workId
const workId = typeof routeWorkId === 'string' ? routeWorkId : ''
const workspace = useWriterWorkspace(workId)
const lastDocument = useWriterLastDocument(workId, workspace)
const workTitle = ref('')
const appTitle = useAppTitle()

// 作品名同时显示在自绘标题栏中央，离开写作页时由下方卸载逻辑清空。
watch(
  workTitle,
  (value) => {
    appTitle.value = value
  },
  { immediate: true },
)

const editor = ref<EditorAdapter | null>(null)
const toolbarTick = ref(0)
const editorKey = ref(0)
const title = ref('')
const savedTitle = ref('')
const titleDocumentId = ref<string | null>(null)
const baseRevision = ref(0)
const versionOpen = ref(false)
const workSearchOpen = ref(false)
const pendingSearchLocate = ref<{ documentId: string; query: string } | null>(null)
const findOpen = ref(false)
const historyDocument = ref<DocumentDetail | null>(null)
const versions = ref<DocumentVersionSummary[]>([])
const versionsLoading = ref(false)
const selectedVersion = ref<DocumentVersionSummary | null>(null)
const versionDetail = ref<DocumentVersionDetail | null>(null)
const versionDetailLoading = ref(false)
const versionRestoring = ref(false)
const versionError = ref<string | null>(null)
let versionRequestId = 0
let wordPreviewTimer: ReturnType<typeof setTimeout> | null = null
const {
  open: mergeExportOpen,
  chapters: mergeExportChapters,
  folders: mergeExportFolders,
  initialSelectedIds: mergeExportInitialIds,
  saving: mergeExportSaving,
  error: mergeExportError,
  openMergeExport,
  closeMergeExport,
  submitMergeExport,
} = useMergeExport({
  workId: () => workId,
  activeDocument: () => workspace.activeDocument.value,
  ensureSaved: () => ensureSavedBeforeChange(),
  sanitizeFilename: (value) => sanitizeFilename(value),
  onNotice: (message) => notify.success(message),
})
const renameDialogOpen = ref(false)
const renameTarget = ref<DocumentSummary | null>(null)
const renameInitialTitle = ref('')
const actionError = ref<string | null>(null)
const {
  importing: appendImporting,
  status: appendImportStatus,
  append: appendImport,
  cancel: cancelAppendImport,
} = useAppendImport({
  workId: () => workId,
  refresh: () => workspace.refresh(),
  openDocument: (id) => workspace.openDocument(id),
  refreshWords: () => refreshTotalWords(),
  onError: (message) => (actionError.value = message),
  onNotice: (message) => notify.success(message),
})
const focusMode = ref(false)
const sidebarOpen = ref(true)
const sidebarTab = ref<'chapters' | 'outline' | 'characters' | 'foreshadows'>('chapters')
const characterPanel = ref<{
  openCharacter: (id: string) => Promise<void>
  reload: () => Promise<void>
} | null>(null)
const outlinePanel = ref<{ openCreate: () => void; reload: () => Promise<void> } | null>(null)
const foreshadowPanel = ref<{
  openCreate: (locator?: ForeshadowLocator | null) => void
  reload: () => Promise<void>
} | null>(null)
const typewriterMode = ref(false)
const folderPickerOpen = ref(false)
const settingsOpen = ref(false)
const settingsTab = ref<WriterSettingsTab>('font')
const typography = useWriterTypography()
const writerFonts = useWriterFonts()
const viewSettings = useWriterViewSettings()
const writerAppearance = useWriterAppearance(viewSettings.settings)
const feedback = useWriterFeedbackController()
const feedbackPanelProps = feedback.panelProps
const feedbackPanelEvents = feedback.panelEvents
const writerSessionStats = useWriterSessionStats()
const dailyGoalPanel = useWriterDailyGoalPanel(writerSessionStats)
const sensitive = useWriterSensitiveCheck(editor)
const characterHighlights = useWriterCharacterHighlights(editor, () => workId)
const now = ref(new Date())
const sessionStart = Date.now()
const chapterBaseWords = ref(0)
let clockTimer: number | null = null
const liveWordCount = ref(0)
const totalWordCount = ref<number | null>(null)
let closeUnlisten: (() => void) | null = null
let allowClose = false
const lastSnapshotAt = new Map<string, number>()

function maybeSnapshot(document: DocumentDetail) {
  const preferences = loadChapterSnapshotPreferences()
  if (!preferences.enabled) return

  const now = Date.now()
  const interval = preferences.intervalMinutes * 60_000
  const last = lastSnapshotAt.get(document.id) ?? 0

  if (now - last < interval) return

  lastSnapshotAt.set(document.id, now)
  void snapshotDocument(document.id, {
    minIntervalSeconds: preferences.intervalMinutes * 60,
    retention: preferences.retention,
  }).catch((cause) => {
    console.warn('章节快照失败', cause)
  })
}

async function forceSnapshot(targetId: string | null = documentId.value) {
  if (!targetId) return

  const preferences = loadChapterSnapshotPreferences()
  if (!preferences.enabled) return

  try {
    await snapshotDocument(targetId, {
      force: true,
      retention: preferences.retention,
    })
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  }
}

const documentId = computed(() => workspace.activeDocument.value?.id ?? null)
const activeFolderName = computed(() => {
  const folderId = workspace.activeDocument.value?.folderId
  if (!folderId) return '未分组'

  return workspace.folders.value.find((folder) => folder.id === folderId)?.name ?? '未分组'
})
const historyCurrentText = computed(() => {
  const target = historyDocument.value
  if (!target) return ''

  if (workspace.activeDocument.value?.id === target.id) {
    return editor.value?.getText() ?? target.contentText ?? ''
  }

  return target.contentText ?? ''
})

const typedWords = computed(() => Math.max(0, liveWordCount.value - chapterBaseWords.value))
const elapsedSeconds = computed(() =>
  Math.max(0, Math.floor((now.value.getTime() - sessionStart) / 1000)),
)
const elapsedLabel = computed(() => formatDuration(elapsedSeconds.value))
const wordSpeed = computed(() =>
  elapsedSeconds.value < 3 ? 0 : Math.round(typedWords.value / (elapsedSeconds.value / 3600)),
)
const currentTimeLabel = computed(() => now.value.toLocaleString('zh-CN', { hour12: false }))

const autoSave = useWriterAutoSave({
  documentId,
  baseRevision,
  getContent: () =>
    (editor.value?.getJSON() as unknown as Record<string, unknown> | undefined) ?? null,
  onSaved: (document) => {
    const previousWordCount = workspace.activeDocument.value?.wordCount ?? document.wordCount
    // 标题重命名可能晚于正文保存返回；正在输入的标题优先展示，但不当作已保存。
    const pendingTitle = titleDocumentId.value === document.id ? title.value.trim() : ''
    const displayTitle = pendingTitle || savedTitle.value || document.title
    workspace.applySavedDocument({ ...document, title: displayTitle })
    baseRevision.value = document.revision
    if (!pendingTitle) savedTitle.value = displayTitle
    maybeSnapshot(document)

    if (totalWordCount.value !== null) {
      totalWordCount.value += document.wordCount - previousWordCount
    }
  },
})

const {
  open: chapterExportOpen,
  target: chapterExportTarget,
  saving: chapterExportSaving,
  error: chapterExportError,
  openExport,
  close: closeChapterExport,
  confirm: confirmChapterExport,
} = useChapterExport({
  activeDocument: () => workspace.activeDocument.value,
  ensureSaved: () => ensureSavedBeforeChange(),
  commitTitle: () => commitTitle(),
  flushBody: () => autoSave.flush(),
  isBodyDirty: () => autoSave.isDirty.value,
  sanitizeFilename: (value) => sanitizeFilename(value),
  onNotice: (message) => notify.success(message),
})

watch(
  () => workspace.activeDocument.value?.id,
  () => {
    syncActiveDocument()
  },
  { immediate: true },
)

watch(
  () => typography.typography.value.fontFamily,
  async (family) => {
    if (!family.startsWith('imported:')) return

    const id = family.slice('imported:'.length)
    await writerFonts.ensureLoaded()

    try {
      await writerFonts.ensureFontLoaded(id)
    } catch (cause) {
      actionError.value = cause instanceof Error ? cause.message : String(cause)
    }
  },
  { immediate: true },
)

onMounted(async () => {
  window.addEventListener('keydown', onWriterKeydown)
  document.addEventListener('visibilitychange', writerSessionStats.onVisibilityChange)
  void writerFonts.load()
  clockTimer = window.setInterval(() => {
    now.value = new Date()
  }, 1000)

  if (!workId) {
    await router.replace({ name: 'writer-desk' })
    return
  }

  const works = await loadWorksSafely()
  const work = works?.find((item) => item.id === workId)

  if (works === null) {
    actionError.value = '无法读取作品信息，请稍后重试。'
  } else if (!work) {
    await router.replace({ name: 'writer-desk' })
    return
  } else {
    workTitle.value = work.title
  }

  await workspace.refresh()
  await refreshTotalWords()
  void characterHighlights.load()

  const requestedDocument = typeof route.query.document === 'string' ? route.query.document : null
  await lastDocument.openPreferred(requestedDocument)

  // 全局搜索通过 ?character=<id> 直接打开角色编辑弹窗。
  const requestedCharacter = route.query.character
  if (typeof requestedCharacter === 'string' && requestedCharacter) {
    sidebarTab.value = 'characters'
    sidebarOpen.value = true
    await nextTick()
    await characterPanel.value?.openCharacter(requestedCharacter)
  }

  try {
    closeUnlisten = await getCurrentWindow().onCloseRequested(async (event) => {
      writerSessionStats.flush()

      if (allowClose) return

      const titlePending = title.value.trim() !== savedTitle.value
      if (!autoSave.isDirty.value && !autoSave.isSaving.value && !titlePending) return

      event.preventDefault()
      await commitTitle()
      await autoSave.flush()
      await forceSnapshot()

      const titleStillPending = title.value.trim() !== savedTitle.value
      if (!autoSave.isDirty.value && !titleStillPending) {
        allowClose = true
        await getCurrentWindow().close()
        return
      }

      // 保存失败：给用户一次明确选择，取消后回到编辑器继续处理。
      const discard = window.confirm('文档尚未保存成功，仍要关闭吗？选择“取消”可返回继续编辑。')
      if (discard) {
        allowClose = true
        await getCurrentWindow().close()
      }
    })
  } catch {
    // 浏览器模式下没有 Tauri 窗口；忽略。
  }
})

onBeforeUnmount(() => {
  // 仅清空本页写入的标题，避免切页时覆盖下一页已设置的值。
  if (appTitle.value === workTitle.value) appTitle.value = ''
  window.removeEventListener('keydown', onWriterKeydown)
  document.removeEventListener('visibilitychange', writerSessionStats.onVisibilityChange)
  writerSessionStats.stop()
  clearWordPreviewTimer()
  if (clockTimer !== null) window.clearInterval(clockTimer)
  clockTimer = null
  autoSave.dispose()
  closeUnlisten?.()
})

onBeforeRouteLeave(async () => {
  writerSessionStats.flush()
  await commitTitle()
  await autoSave.flush()
  await forceSnapshot()
  if (!autoSave.isDirty.value && title.value.trim() === savedTitle.value) return true
  return window.confirm('文档尚未保存，仍要离开吗？')
})

function syncActiveDocument() {
  const document = workspace.activeDocument.value
  versionRequestId += 1
  clearWordPreviewTimer()

  if (pendingSearchLocate.value && pendingSearchLocate.value.documentId !== document?.id) {
    pendingSearchLocate.value = null
  }

  autoSave.resetForDocument()
  actionError.value = null

  if (!document) {
    title.value = ''
    savedTitle.value = ''
    titleDocumentId.value = null
    baseRevision.value = 0
    editor.value = null
    editorKey.value += 1
    versions.value = []
    selectedVersion.value = null
    versionDetail.value = null
    versionDetailLoading.value = false
    versionError.value = null
    liveWordCount.value = 0
    chapterBaseWords.value = 0
    writerSessionStats.stop()
    return
  }

  title.value = document.title
  savedTitle.value = document.title
  titleDocumentId.value = document.id
  baseRevision.value = document.revision
  editorKey.value += 1
  versions.value = []
  selectedVersion.value = null
  versionDetail.value = null
  versionDetailLoading.value = false
  versionError.value = null
  liveWordCount.value = document.wordCount
  chapterBaseWords.value = document.wordCount
  writerSessionStats.begin(document.id, document.wordCount)

  if (versionOpen.value) {
    void loadVersions()
  }
}

/**
 * 切换文档/文件夹/新建或打开回收站前先落盘。
 * 保存失败时让用户明确选择：继续会丢失未保存内容，取消则留在当前文档。
 */
async function ensureSavedBeforeChange(): Promise<boolean> {
  if (!(await commitTitle())) return false

  if (!autoSave.isDirty.value && !autoSave.isSaving.value) return true

  await autoSave.flush()

  if (!autoSave.isDirty.value) return true

  return window.confirm('当前文档尚未保存成功，继续操作会丢失未保存的修改。仍要继续吗？')
}

async function onSelectFolder(scope: FolderScope) {
  if (!(await ensureSavedBeforeChange())) return
  await workspace.selectFolder(scope)
}

const {
  open: trashOpen,
  scope: trashScope,
  openTrash,
  close: closeTrash,
  onChanged: onTrashChanged,
} = useWriterTrash({
  beforeOpen: ensureSavedBeforeChange,
  onRefresh: (scope) => {
    if (scope === 'character') {
      void characterPanel.value?.reload()
      void characterHighlights.load()
    } else if (scope === 'outline') {
      void outlinePanel.value?.reload()
    } else if (scope === 'foreshadow') {
      void foreshadowPanel.value?.reload()
    } else {
      void workspace.refresh()
      void refreshTotalWords()
    }
  },
})

async function onOpenDocument(id: string) {
  if (!(await ensureSavedBeforeChange())) return
  await workspace.openDocument(id)
}

async function onCreateDocument() {
  if (!(await ensureSavedBeforeChange())) return
  await workspace.createNewDocument()
}
const onOutlineDeleted = (id: string) => {
  if (workspace.activeDocument.value?.id === id) workspace.activeDocument.value = null
  void outlinePanel.value?.reload()
}

function onEditorReady(adapter: EditorAdapter) {
  editor.value = adapter
  sensitive.schedule(0)
  characterHighlights.schedule(0)

  const pending = pendingSearchLocate.value
  if (pending && workspace.activeDocument.value?.id === pending.documentId) {
    pendingSearchLocate.value = null
    window.setTimeout(() => {
      adapter.findText(pending.query)
    }, 0)
  }
}

function onEditorUpdate() {
  autoSave.markDirty()
  liveWordCount.value = countWords(documentTextFromJson(editor.value?.getJSON()))
  writerSessionStats.setWordCount(liveWordCount.value)
  sensitive.schedule()
  characterHighlights.schedule()

  // 列表字数按 300ms 节流预览，避免每次按键都过滤整份目录。
  if (wordPreviewTimer === null) {
    wordPreviewTimer = setTimeout(() => {
      wordPreviewTimer = null
      workspace.previewActiveDocument({ wordCount: liveWordCount.value })
    }, 300)
  }
}

function clearWordPreviewTimer() {
  if (wordPreviewTimer !== null) {
    clearTimeout(wordPreviewTimer)
    wordPreviewTimer = null
  }
}

function onTitleInput() {
  const document = workspace.activeDocument.value
  if (!document || titleDocumentId.value !== document.id) return

  workspace.previewActiveDocument({
    title: title.value.trim() || savedTitle.value || document.title,
  })
}

function onEditorBlur() {
  // 点击侧栏、工具栏或窗口外时尽快落盘；失败仍由状态栏提示和重试。
  void autoSave.flush()
}

async function refreshTotalWords() {
  if (!workId) {
    totalWordCount.value = null
    return
  }

  try {
    totalWordCount.value = await getDocumentWordTotal(workId)
  } catch {
    // 状态栏是辅助信息，读取失败时隐藏全书字数，不打断写作。
    totalWordCount.value = null
  }
}

async function loadWorksSafely() {
  try {
    // 写作页允许通过 ID 打开隐藏作品；码字台是否展示隐藏作品仍由自身控制。
    return await listWriterWorks(false, true)
  } catch {
    return null
  }
}

function goToDesk() {
  void router.push({ name: 'writer-desk' })
}

function toggleFocusMode() {
  focusMode.value = !focusMode.value
  if (focusMode.value) {
    settingsOpen.value = false
    versionOpen.value = false
  }
}

function toggleSidebar() {
  sidebarOpen.value = !sidebarOpen.value
}

function onWriterKeydown(event: KeyboardEvent) {
  if (event.key !== 'Escape') return

  // Esc 按层级退出：先关面板，再退专注，避免误触返回。
  if (versionOpen.value) {
    versionOpen.value = false
    return
  }

  if (settingsOpen.value) {
    settingsOpen.value = false
    return
  }

  if (focusMode.value) {
    focusMode.value = false
  }
}

function toggleTypewriterMode() {
  typewriterMode.value = !typewriterMode.value
}

function openSettings(tab: WriterSettingsTab) {
  if (settingsOpen.value && settingsTab.value === tab) {
    settingsOpen.value = false
    return
  }

  settingsTab.value = tab
  settingsOpen.value = true
  versionOpen.value = false
}

async function importFont(path: string) {
  try {
    const font = await writerFonts.importFont(path)
    typography.updatePartial({ fontFamily: `imported:${font.id}` })
    await writerFonts.ensureFontLoaded(font.id)
  } catch (cause) {
    actionError.value = cause instanceof Error ? cause.message : String(cause)
  }
}

async function deleteFont(id: string) {
  try {
    await writerFonts.removeFont(id)
    if (typography.typography.value.fontFamily === `imported:${id}`) {
      typography.updatePartial({ fontFamily: 'sans' })
    }
  } catch (cause) {
    actionError.value = cause instanceof Error ? cause.message : String(cause)
  }
}

function resetWriterSettings() {
  typography.reset()
  feedback.reset()
}

function formatDuration(totalSeconds: number): string {
  const hours = Math.floor(totalSeconds / 3600)
  const minutes = Math.floor((totalSeconds % 3600) / 60)
  const seconds = totalSeconds % 60
  return `${hours}:${String(minutes).padStart(2, '0')}:${String(seconds).padStart(2, '0')}`
}

async function commitTitle(): Promise<boolean> {
  const document = workspace.activeDocument.value
  if (!document || titleDocumentId.value !== document.id) return true

  const next = title.value.trim()
  if (!next) {
    title.value = savedTitle.value
    return true
  }

  if (next === savedTitle.value) {
    title.value = next
    return true
  }

  const saved = await workspace.renameActiveDocument(next)
  if (!saved) return false

  savedTitle.value = next
  title.value = next
  return true
}

/** 一键排版：合并连续空段落并去掉首尾空行。 */
function tidyParagraphs() {
  if (!editor.value) return

  if (!window.confirm('将合并连续空段落并去掉首尾空行，可能修改正文排版。继续？')) {
    return
  }

  const removed = editor.value.tidyParagraphs()

  if (removed > 0) {
    notify.success(`已整理 ${removed} 处空段落`)
    return
  }

  notify.info('没有需要整理的空白段落')
}

async function insertImage() {
  const document = workspace.activeDocument.value
  if (!document || !editor.value) return

  const path = await open({
    multiple: false,
    filters: [{ name: '图片', extensions: ['png', 'jpg', 'jpeg', 'webp', 'gif'] }],
  })

  if (!path || Array.isArray(path)) return

  try {
    const asset = await uploadDocumentAsset({
      documentId: document.id,
      sourcePath: path,
    })
    // 默认按正文宽度的 50% 插入，避免大图铺满版心；选中图片后可在格式条调整。
    editor.value.setImage(asset.relativePath, '', 50)
    autoSave.markDirty()
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  }
}

/** 把整本书追加到当前作品末尾，支持 TXT / MD / EPUB / DOCX。 */
async function importChapters() {
  if (!(await ensureSavedBeforeChange())) return

  const path = await open({
    multiple: false,
    filters: [
      {
        name: '书籍 / 文本 / Word',
        extensions: ['md', 'markdown', 'txt', 'epub', 'docx'],
      },
    ],
  })

  if (!path || Array.isArray(path)) return

  await appendImport(path)
}

// 导出统一走 onExportCurrentChapter → ChapterExportDialog，支持 TXT / Markdown。

function toggleWorkSearch() {
  workSearchOpen.value = !workSearchOpen.value
  if (workSearchOpen.value) findOpen.value = false
}

function toggleFindReplace() {
  findOpen.value = !findOpen.value
  if (findOpen.value) workSearchOpen.value = false
}

async function openWorkSearchResult(documentId: string, query: string) {
  if (workspace.activeDocument.value?.id === documentId) {
    editor.value?.findText(query)
    return
  }

  pendingSearchLocate.value = { documentId, query }
  await workspace.openDocument(documentId)
}

/** 正文右键「伏笔」：切到伏笔页签；有选区时预填埋下位置。 */
async function openForeshadowFromEditor(locator: ForeshadowLocator | null) {
  sidebarTab.value = 'foreshadows'
  sidebarOpen.value = true
  await nextTick()
  foreshadowPanel.value?.openCreate(locator)
}

const foreshadowMenu = useWriterForeshadowMenu(editor, {
  activeDocument: () => workspace.activeDocument.value,
  currentTitle: () => title.value,
  onForeshadow: (locator) => void openForeshadowFromEditor(locator),
  onNotice: (message) => notify.success(message),
  onError: (message) => (actionError.value = message),
})

const onLocateForeshadow = (locator: ForeshadowLocator) =>
  void openWorkSearchResult(locator.documentId, locator.text)

async function openChapterHistory(document: DocumentSummary) {
  if (workspace.activeDocument.value?.id === document.id) {
    if (!(await commitTitle())) return
    await autoSave.flush()
    historyDocument.value = workspace.activeDocument.value
  } else {
    try {
      historyDocument.value = await getDocument(document.id)
    } catch (cause) {
      actionError.value = toIpcError(cause).message
      return
    }
  }

  versionOpen.value = true
  versionError.value = null
  selectedVersion.value = null
  versionDetail.value = null
  await loadVersions()
}

async function toggleVersions() {
  if (versionOpen.value) {
    versionOpen.value = false
    return
  }

  const document = workspace.activeDocument.value
  if (document) await openChapterHistory(document)
}

async function loadVersions() {
  const document = historyDocument.value
  if (!document) return

  versionsLoading.value = true
  versionError.value = null

  try {
    const list = await listDocumentVersions(document.id, 100)
    versions.value = list
    const preferred = selectedVersion.value
      ? list.find((version) => version.id === selectedVersion.value?.id)
      : null
    await selectVersion(preferred ?? list[0] ?? null)
  } catch (cause) {
    versionError.value = toIpcError(cause).message
  } finally {
    versionsLoading.value = false
  }
}

async function selectVersion(version: DocumentVersionSummary | null) {
  selectedVersion.value = version
  versionDetail.value = null

  if (!version) return

  const document = historyDocument.value
  if (!document) return

  const current = ++versionRequestId
  versionDetailLoading.value = true
  versionError.value = null

  try {
    const detail = await getDocumentVersion(document.id, version.id)
    if (current === versionRequestId) versionDetail.value = detail
  } catch (cause) {
    if (current === versionRequestId) {
      versionError.value = toIpcError(cause).message
    }
  } finally {
    if (current === versionRequestId) versionDetailLoading.value = false
  }
}

async function createManualVersion() {
  const document = historyDocument.value
  if (!document) return

  const isCurrent = workspace.activeDocument.value?.id === document.id

  if (isCurrent) {
    await autoSave.flush()

    if (autoSave.isDirty.value) {
      versionError.value = '当前内容尚未保存成功，已取消创建快照。'
      return
    }
  }

  try {
    await createDocumentVersion({
      id: document.id,
      baseRevision: isCurrent ? baseRevision.value : document.revision,
    })
    selectedVersion.value = null
    await loadVersions()
  } catch (cause) {
    versionError.value = toIpcError(cause).message
  }
}

async function restoreVersion(version: DocumentVersionSummary) {
  const document = historyDocument.value
  if (!document) return

  const isCurrent = workspace.activeDocument.value?.id === document.id
  const label = version.isAuto ? '自动快照' : (version.changeSummary ?? '手动快照')
  if (
    !window.confirm(
      `恢复到版本 v${version.versionNumber}（${label}）？\n\n将替换${isCurrent ? '当前' : '该'}章节的正文，标题保持不变。\n恢复前会先保存当前正文为版本快照，并生成一个新的恢复版本。`,
    )
  ) {
    return
  }

  if (isCurrent) {
    await autoSave.flush()

    if (autoSave.isDirty.value) {
      const copy = window.confirm(
        '当前内容尚未保存成功，无法直接恢复版本。是否先将当前内容复制为新文档？',
      )
      if (copy) {
        const created = await copyCurrentContentToNewDocument('未保存副本')
        if (created) {
          versionError.value = '当前内容已复制为新文档，请确认后再恢复版本。'
        }
      } else {
        versionError.value = '当前内容尚未保存成功，已取消恢复版本。'
      }
      return
    }
  }

  versionRestoring.value = true
  versionError.value = null

  try {
    await forceSnapshot(document.id)
    const restored = await restoreDocumentVersion({
      id: document.id,
      versionId: version.id,
      baseRevision: isCurrent ? baseRevision.value : document.revision,
    })

    if (isCurrent) {
      const previousWordCount = workspace.activeDocument.value?.wordCount ?? restored.wordCount
      workspace.applySavedDocument(restored)
      baseRevision.value = restored.revision
      title.value = restored.title
      savedTitle.value = restored.title
      liveWordCount.value = restored.wordCount
      chapterBaseWords.value = restored.wordCount
      if (totalWordCount.value !== null) {
        totalWordCount.value += restored.wordCount - previousWordCount
      }
      editorKey.value += 1
      autoSave.resetForDocument()
    } else {
      await workspace.loadDocuments()
      await refreshTotalWords()
    }

    historyDocument.value = restored
    selectedVersion.value = null
    await loadVersions()
  } catch (cause) {
    versionError.value = toIpcError(cause).message
  } finally {
    versionRestoring.value = false
  }
}

async function reloadFromServer() {
  const id = documentId.value
  if (!id) return

  if (!(await ensureSavedBeforeChange())) return

  await workspace.openDocument(id)
  syncActiveDocument()
}

async function copyCurrentContentToNewDocument(suffix: string): Promise<boolean> {
  const document = workspace.activeDocument.value
  const content = editor.value?.getJSON() as unknown as Record<string, unknown> | undefined
  if (!document || !content) {
    actionError.value = '当前编辑器内容不可用，无法创建副本。'
    return false
  }

  try {
    const created = await createDocument({
      workId,
      title: `${document.title}（${suffix}）`,
      folderId: document.folderId,
      contentJson: content,
    })
    await workspace.refresh()
    await workspace.openDocument(created.id)
    await refreshTotalWords()
    return true
  } catch (cause) {
    actionError.value = toIpcError(cause).message
    return false
  }
}

function copyConflictToNewDocument() {
  void copyCurrentContentToNewDocument('冲突副本')
}

async function onPickFolder(folderId: string | null) {
  const document = workspace.activeDocument.value
  if (!document) return

  folderPickerOpen.value = false
  await workspace.moveDocumentToFolder(document.id, folderId)
}
async function deleteCurrentDocument() {
  const document = workspace.activeDocument.value
  if (!document) return

  if (!window.confirm(`将「${document.title}」移入回收站？`)) return

  // 删除前先提交标题并落盘正文，避免确认框触发的 blur 与删除请求竞态。
  if (!(await commitTitle())) return
  await autoSave.flush()

  if (autoSave.isDirty.value) {
    const confirmed = window.confirm(
      '当前内容尚未保存成功，仍要移入回收站吗？取消后可返回继续编辑。',
    )
    if (!confirmed) return
  }

  await forceSnapshot()
  await workspace.deleteActiveDocument()
  await refreshTotalWords()
}

/** 右键菜单：导出任意章节；当前章节先落盘，避免导出旧内容。 */
async function onExportDocument(document: DocumentSummary) {
  await openExport(document)
}

/** 顶部导出：打开多选章节合并导出，默认选中当前章节。 */
async function onExportCurrentChapter() {
  const document = workspace.activeDocument.value
  if (document) await openMergeExport(document)
}

/** 右键菜单：按 ID 重命名，当前章节先提交标题。 */
async function onRenameDocument(document: DocumentSummary) {
  if (workspace.activeDocument.value?.id === document.id) {
    if (!(await commitTitle())) return
  }

  const currentTitle =
    workspace.activeDocument.value?.id === document.id
      ? workspace.activeDocument.value.title
      : document.title

  renameTarget.value = document
  renameInitialTitle.value = currentTitle
  renameDialogOpen.value = true
}

async function submitRename(next: string) {
  const document = renameTarget.value
  renameDialogOpen.value = false
  renameTarget.value = null
  if (!document) return

  const titleText = next.trim()
  if (!titleText || titleText === renameInitialTitle.value) return

  const saved = await workspace.renameDocumentById(document.id, titleText)

  if (saved && workspace.activeDocument.value?.id === document.id) {
    title.value = titleText
    savedTitle.value = titleText
  }
}

function closeRenameDialog() {
  renameDialogOpen.value = false
  renameTarget.value = null
}

/** 右键菜单：删除非当前章节；当前章节复用已有的保存保护流程。 */
async function onDeleteDocument(document: DocumentSummary) {
  if (workspace.activeDocument.value?.id === document.id) {
    await deleteCurrentDocument()
    return
  }

  if (!window.confirm(`将「${document.title}」移入回收站？`)) return

  if (await workspace.deleteDocumentById(document.id)) {
    await refreshTotalWords()
  }
}

function sanitizeFilename(value: string): string {
  return value.replace(/[\\/:*?"<>|]/g, '_').trim() || '未命名文档'
}
</script>

<template>
  <section class="relative flex h-full min-h-0 flex-col overflow-hidden" :class="{ 'writer-focus-mode': focusMode }" :style="writerAppearance.style.value" :data-writer-theme="writerAppearance.themeSide.value">
    <WriterBackgroundLayer :layer-style="writerAppearance.backgroundLayerStyle.value" />
    <!-- 顶部工具栏通栏：目录与正文从它下方开始。 -->
    <WriterToolbar
      v-if="!focusMode && workspace.activeDocument.value"
      :editor="editor"
      :tick="toolbarTick"
      :suppress-format-bar="settingsOpen || workSearchOpen || findOpen || versionOpen"
      @insert-image="insertImage"
    >
      <template #start>
        <WriterNavButton
          class="mr-1"
          icon="back"
          label="码字台"
          title="返回码字台"
          @click="goToDesk"
        />
        <WriterNavButton icon="toc" label="目录" title="显示 / 隐藏目录" @click="toggleSidebar" />
        <span class="mx-1 h-5 w-px shrink-0 bg-line" />
      </template>

      <template #end>
        <WriterNavButton
          icon="folder-move"
          :label="`移到${activeFolderName}`"
          :title="`移动到分组（当前：${activeFolderName}）`"
          @click="folderPickerOpen = true"
        />

        <span class="mx-1 h-5 w-px bg-line" />

        <WriterNavButton
          icon="search"
          label="搜索"
          title="全文搜索"
          :active="workSearchOpen"
          @click="toggleWorkSearch"
        />
        <WriterNavButton
          icon="find"
          label="查找"
          title="查找替换"
          :active="findOpen"
          @click="toggleFindReplace"
        />
        <WriterNavButton
          icon="history"
          label="章节历史"
          title="章节历史"
          @click="toggleVersions"
        />
        <WriterNavButton
          icon="font"
          label="字体"
          title="字体设置"
          :active="settingsOpen && settingsTab === 'font'"
          @click="openSettings('font')"
        />
        <WriterNavButton icon="tidy" label="排版" title="一键排版" @click="tidyParagraphs" />
        <WriterNavButton
          icon="more"
          label="更多"
          title="更多写作设置"
          :active="settingsOpen && settingsTab !== 'font'"
          @click="openSettings('display')"
        />
        <WriterNavButton
          icon="trash"
          label="删除"
          title="删除当前章节"
          danger
          @click="deleteCurrentDocument"
        />
      </template>
    </WriterToolbar>

    <!-- 没有打开章节时保留同高的简化顶栏，书名显示在窗口标题栏。 -->
    <div
      v-else-if="!focusMode"
      class="chrome-scope relative flex h-12 shrink-0 items-center gap-1 border-b border-line bg-canvas/60 px-3 text-xs"
    >
      <WriterNavButton icon="back" label="码字台" title="返回码字台" @click="goToDesk" />
      <span class="mx-1 h-5 w-px bg-line" />
      <WriterNavButton icon="toc" label="目录" title="显示 / 隐藏目录" @click="toggleSidebar" />
      <WriterNavButton
        icon="more"
        label="更多"
        title="更多写作设置"
        @click="openSettings('display')"
      />
    </div>

    <div class="relative flex min-h-0 flex-1">
      <WriterSidebar
        v-if="!focusMode && sidebarOpen"
        :folders="workspace.folders.value"
        :documents="workspace.documents.value"
        :active-folder="workspace.activeFolder.value"
        :active-document-id="workspace.activeDocument.value?.id ?? null"
        :loading="workspace.loading.value"
        :auto-locate="viewSettings.settings.value.autoLocateDocument"
        :search-query="workspace.query.value"
        :tab="sidebarTab"
        @update:search-query="workspace.query.value = $event"
        @update:tab="sidebarTab = $event"
        @select-folder="onSelectFolder"
        @open-document="onOpenDocument"
        @create-document="onCreateDocument"
        @create-outline="outlinePanel?.openCreate()"
        @import-chapters="importChapters"
        @export-chapters="onExportCurrentChapter"
        @create-folder="workspace.createFolder"
        @rename-folder="workspace.renameFolder"
        @delete-folder="workspace.deleteFolder"
        @open-trash="openTrash('chapter')"
        @reorder-documents="workspace.reorderDocumentList"
        @export-document="onExportDocument"
        @rename-document="onRenameDocument"
        @merge-export-document="openMergeExport"
        @history-document="openChapterHistory"
        @delete-document="onDeleteDocument"
      >
        <template #outline>
          <WriterOutlinePanel ref="outlinePanel" :work-id="workId" :active-document-id="workspace.activeDocument.value?.id ?? null" @open-document="onOpenDocument" @open-trash="openTrash('outline')" @deleted="onOutlineDeleted" />
        </template>
        <template #characters>
          <WriterCharacterPanel
            ref="characterPanel"
            :work-id="workId"
            @changed="characterHighlights.load(); workspace.loadDocuments()"
            @open-profile-document="onOpenDocument"
            @open-document="onOpenDocument"
            @open-trash="openTrash('character')"
          />
        </template>
        <template #foreshadows>
          <WriterForeshadowPanel
            ref="foreshadowPanel"
            :work-id="workId"
            :capture-locator="foreshadowMenu.captureLocator"
            @open-trash="openTrash('foreshadow')"
            @locate="onLocateForeshadow"
          />
        </template>
      </WriterSidebar>

      <main class="flex min-w-0 flex-1 flex-col">
        <div v-if="workspace.error.value" class="px-6 pt-4">
          <ErrorBanner :message="workspace.error.value" />
        </div>
        <div v-if="actionError" class="px-6 pt-4">
          <ErrorBanner :message="actionError" />
        </div>
        <template v-if="workspace.activeDocument.value">
          <div class="relative flex min-h-0 flex-1">
            <WriterEditor
              :key="editorKey"
              :content="workspace.activeDocument.value.contentJson"
              :typography-style="typography.style.value"
              :typewriter="typewriterMode"
              :ruled-lines="typography.typography.value.ruledLines"
              :rule-style="typography.typography.value.ruleStyle"
              @ready="onEditorReady"
              @update="onEditorUpdate"
              @typing="feedback.onTyping"
              @selection-change="toolbarTick += 1"
              @blur="onEditorBlur"
              @contextmenu="foreshadowMenu.openAt"
            >
              <template #header>
                <input
                  v-model="title"
                  type="text"
                  class="writer-chapter-title"
                  placeholder="无标题文档"
                  @input="onTitleInput"
                  @keydown.enter.prevent="commitTitle"
                  @blur="commitTitle"
                />
              </template>
            </WriterEditor>

            <WriterSettingsPanel
              v-if="settingsOpen && !focusMode"
              :tab="settingsTab"
              :view="viewSettings.settings.value"
              :typography="typography.typography.value"
              :fonts="writerFonts.fonts.value"
              :fonts-loading="writerFonts.loading.value"
              :fonts-error="writerFonts.error.value"
              :typewriter-mode="typewriterMode"
              :focus-mode="focusMode"
              v-bind="{ ...feedbackPanelProps, appearanceSummary: writerAppearance.appearanceSummary.value }"
              v-on="feedbackPanelEvents"
              @update:tab="settingsTab = $event"
              @update:view="viewSettings.update"
              @update:typography="typography.update"
              @import-font="importFont"
              @delete-font="deleteFont"
              @toggle-typewriter="toggleTypewriterMode"
              @toggle-focus="toggleFocusMode"
              @reset="resetWriterSettings"
              @close="settingsOpen = false"
            />

            <ChapterHistoryDialog
              :open="versionOpen && !focusMode"
              :document-id="historyDocument?.id ?? null"
              :versions="versions"
              :loading="versionsLoading"
              :selected-version="selectedVersion"
              :detail="versionDetail"
              :detail-loading="versionDetailLoading"
              :current-text="historyCurrentText"
              :restoring="versionRestoring"
              :error="versionError"
              @close="versionOpen = false"
              @refresh="loadVersions"
              @create="createManualVersion"
              @select="selectVersion"
              @restore="restoreVersion"
            />

            <WorkSearchPanel
              :open="workSearchOpen && !focusMode"
              :work-id="workId"
              :active-document-id="documentId"
              @close="workSearchOpen = false"
              @open-document="openWorkSearchResult"
            />

            <FindReplacePanel
              :open="findOpen && !focusMode"
              :editor="editor"
              @close="findOpen = false"
            />

            <TextPromptDialog
              :open="renameDialogOpen"
              title="重命名章节"
              :initial-value="renameInitialTitle"
              placeholder="章节标题"
              @confirm="submitRename"
              @close="closeRenameDialog"
            />
          </div>

          <WriterStatusBar
            v-if="!viewSettings.settings.value.hideStatusBar"
            :word-count="liveWordCount"
            :total-word-count="totalWordCount"
            :save-status="autoSave.status.value"
            :save-label="autoSave.statusLabel.value"
            :error-message="autoSave.saveError.value?.message"
            :conflict-revision="autoSave.conflictRevision.value"
            :focus-mode="focusMode"
            :typewriter-mode="typewriterMode"
            :show-time="viewSettings.settings.value.showSystemTime"
            :current-time="currentTimeLabel"
            :show-speed="viewSettings.settings.value.showWordSpeed"
            :typed-words="typedWords"
            :speed="wordSpeed"
            :elapsed="elapsedLabel"
            :today-words="dailyGoalPanel.todayWords.value"
            :daily-goal="dailyGoalPanel.goal.value"
            :sensitive-enabled="sensitive.words.settings.value.enabled"
            :sensitive-count="sensitive.count.value"
            @retry="autoSave.retry"
            @reload="reloadFromServer"
            @copy="copyConflictToNewDocument"
            @toggle-focus="toggleFocusMode"
            @toggle-typewriter="toggleTypewriterMode"
            @open-daily-goal="dailyGoalPanel.openCard"
            @open-sensitive-words="sensitive.openDialog"
          />
        </template>

        <div v-else class="flex min-h-0 flex-1">
          <WriterEditorEmptyState @create="onCreateDocument" />

          <WriterSettingsPanel
            v-if="settingsOpen && !focusMode"
            :tab="settingsTab"
            :view="viewSettings.settings.value"
            :typography="typography.typography.value"
            :fonts="writerFonts.fonts.value"
            :fonts-loading="writerFonts.loading.value"
            :fonts-error="writerFonts.error.value"
            :typewriter-mode="typewriterMode"
            :focus-mode="focusMode"
            v-bind="{ ...feedbackPanelProps, appearanceSummary: writerAppearance.appearanceSummary.value }"
            v-on="feedbackPanelEvents"
            @update:tab="settingsTab = $event"
            @update:view="viewSettings.update"
            @update:typography="typography.update"
            @import-font="importFont"
            @delete-font="deleteFont"
            @toggle-typewriter="toggleTypewriterMode"
            @toggle-focus="toggleFocusMode"
            @reset="resetWriterSettings"
            @close="settingsOpen = false"
          />
        </div>
      </main>
    </div>

    <WriterTrashDialog
      :open="trashOpen"
      :work-id="workId"
      :initial-scope="trashScope"
      @close="closeTrash"
      @changed="onTrashChanged"
    />

    <ChapterExportDialog
      :open="chapterExportOpen"
      :title="chapterExportTarget?.title ?? ''"
      :saving="chapterExportSaving"
      :error="chapterExportError"
      @close="closeChapterExport"
      @submit="confirmChapterExport"
    />

    <ChapterMergeExportDialog
      :open="mergeExportOpen"
      :work-title="workTitle || '作品'"
      :chapters="mergeExportChapters"
      :folders="mergeExportFolders"
      :initial-selected-ids="mergeExportInitialIds"
      :saving="mergeExportSaving"
      :error="mergeExportError"
      @close="closeMergeExport"
      @submit="submitMergeExport"
    />

    <WriterFolderPicker
      :open="folderPickerOpen && !focusMode"
      :folders="workspace.folders.value"
      :current-folder-id="workspace.activeDocument.value?.folderId ?? null"
      @close="folderPickerOpen = false"
      @pick="onPickFolder"
    />

    <WriterDailyGoalCard
      :open="dailyGoalPanel.cardOpen.value"
      :today-words="dailyGoalPanel.todayWords.value"
      :goal="dailyGoalPanel.goal.value"
      :session-words="dailyGoalPanel.sessionSnapshot.value.words"
      :session-focus-seconds="dailyGoalPanel.sessionSnapshot.value.focusSeconds"
      :session-idle-seconds="dailyGoalPanel.sessionSnapshot.value.idleSeconds"
      :streak-days="dailyGoalPanel.streakDays.value"
      :loading="dailyGoalPanel.loading.value"
      @close="dailyGoalPanel.closeCard"
      @edit-goal="dailyGoalPanel.dialogOpen.value = true"
    />

    <WriterDailyGoalDialog
      :open="dailyGoalPanel.dialogOpen.value"
      :initial-goal="dailyGoalPanel.goal.value"
      @save="dailyGoalPanel.saveGoal"
      @close="dailyGoalPanel.dialogOpen.value = false"
    />

    <WriterSensitiveWordsDialog
      :open="sensitive.dialogOpen.value"
      :controller="sensitive.words"
      @close="sensitive.closeDialog"
    />

    <WriterEditorContextMenu :menu="foreshadowMenu.menu" @select="foreshadowMenu.select" />

    <WriterImportOverlay
      :open="appendImporting"
      :status="appendImportStatus"
      @cancel="cancelAppendImport"
    />

    <WriterTypingEffects :ref="feedback.setEffects" />
  </section>
</template>
