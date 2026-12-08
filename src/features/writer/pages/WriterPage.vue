<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { onBeforeRouteLeave, useRoute, useRouter } from 'vue-router'

import ErrorBanner from '@/components/ui/ErrorBanner.vue'
import TextPromptDialog from '@/components/ui/TextPromptDialog.vue'
import ChapterExportDialog from '@/features/writer/components/ChapterExportDialog.vue'
import ChapterHistoryDialog from '@/features/writer/components/ChapterHistoryDialog.vue'
import ChapterMergeExportDialog from '@/features/writer/components/ChapterMergeExportDialog.vue'
import FindReplacePanel from '@/features/writer/components/FindReplacePanel.vue'
import WorkSearchPanel from '@/features/writer/components/WorkSearchPanel.vue'
import WriterEditor from '@/features/writer/components/WriterEditor.vue'
import WriterSettingsPanel, {
  type WriterSettingsTab,
} from '@/features/writer/components/WriterSettingsPanel.vue'
import WriterSidebar from '@/features/writer/components/WriterSidebar.vue'
import WriterStatusBar from '@/features/writer/components/WriterStatusBar.vue'
import WriterToolbar from '@/features/writer/components/WriterToolbar.vue'
import { useWriterAutoSave } from '@/features/writer/composables/useWriterAutoSave'
import { useWriterFonts } from '@/features/writer/composables/useWriterFonts'
import { useWriterTypography } from '@/features/writer/composables/useWriterTypography'
import { useWriterViewSettings } from '@/features/writer/composables/useWriterViewSettings'
import {
  useWriterWorkspace,
  type FolderScope,
} from '@/features/writer/composables/useWriterWorkspace'
import { uploadDocumentAsset } from '@/features/writer/services/documentAssets'
import {
  createDocument,
  getDocument,
  getDocumentWordTotal,
  listDocumentTree,
} from '@/features/writer/services/documents'
import { listDocumentFolders } from '@/features/writer/services/documentFolders'
import { snapshotDocument } from '@/features/writer/services/documentSnapshots'
import { loadChapterSnapshotPreferences } from '@/features/settings/services/backupPreferences'
import {
  prepareChapterExport,
  writeChapterExport,
  type ChapterExportFormat,
} from '@/features/writer/services/chapterExport'
import {
  prepareMergeChapterExport,
  writeMergeChapterExport,
  type MergeChapterExportFormat,
} from '@/features/writer/services/chapterMergeExport'
import { compareChapterOrder } from '@/features/writer/services/workExport'
import { listWriterWorks } from '@/features/writer/services/writerWorks'
import { convertWriterImportChapters } from '@/features/writer/services/writerImport'
import { appendWriterImport, prepareWriterImport } from '@/features/writer/services/writerWorks'
import {
  createDocumentVersion,
  getDocumentVersion,
  listDocumentVersions,
  restoreDocumentVersion,
} from '@/features/writer/services/documentVersions'
import type { EditorAdapter } from '@/features/writer/services/editor/editorAdapter'
import { countWords } from '@/features/writer/services/wordCount'
import { open, save } from '@/platform/dialog'
import { getCurrentWindow } from '@/platform/window'
import { toIpcError } from '@/services/ipc/invoke'
import type {
  DocumentDetail,
  DocumentFolder,
  DocumentSummary,
  DocumentTreeItem,
  DocumentVersionDetail,
  DocumentVersionSummary,
} from '@/types/app'

const route = useRoute()
const router = useRouter()
const routeWorkId = route.params.workId
const workId = typeof routeWorkId === 'string' ? routeWorkId : ''
const workspace = useWriterWorkspace(workId)
const workTitle = ref('')
const editor = ref<EditorAdapter | null>(null)
const toolbarTick = ref(0)
const editorKey = ref(0)
const title = ref('')
const savedTitle = ref('')
const titleDocumentId = ref<string | null>(null)
const baseRevision = ref(0)
const versionOpen = ref(false)
const workSearchOpen = ref(false)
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
const chapterExportOpen = ref(false)
const chapterExportTarget = ref<DocumentSummary | null>(null)
const chapterExportSaving = ref(false)
const chapterExportError = ref<string | null>(null)
const mergeExportOpen = ref(false)
const mergeExportChapters = ref<DocumentTreeItem[]>([])
const mergeExportFolders = ref<DocumentFolder[]>([])
const mergeExportInitialIds = ref<string[]>([])
const mergeExportSaving = ref(false)
const mergeExportError = ref<string | null>(null)
const renameDialogOpen = ref(false)
const renameTarget = ref<DocumentSummary | null>(null)
const renameInitialTitle = ref('')
const actionError = ref<string | null>(null)
const actionNotice = ref<string | null>(null)
const focusMode = ref(false)
const sidebarOpen = ref(true)
const typewriterMode = ref(false)
const settingsOpen = ref(false)
const settingsTab = ref<WriterSettingsTab>('font')
const typography = useWriterTypography()
const writerFonts = useWriterFonts()
const viewSettings = useWriterViewSettings()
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

  const requestedDocument = route.query.document
  if (typeof requestedDocument === 'string' && requestedDocument) {
    await workspace.openDocumentInWork(requestedDocument, workId)
  }

  try {
    closeUnlisten = await getCurrentWindow().onCloseRequested(async (event) => {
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
  window.removeEventListener('keydown', onWriterKeydown)
  clearWordPreviewTimer()
  if (clockTimer !== null) window.clearInterval(clockTimer)
  clockTimer = null
  autoSave.dispose()
  closeUnlisten?.()
})

onBeforeRouteLeave(async () => {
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
  autoSave.resetForDocument()
  actionError.value = null
  actionNotice.value = null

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

  if (versionOpen.value) {
    void loadVersions()
  }
}

/**
 * 切换文档/文件夹/回收站/新建前先落盘。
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

async function onSetTrash(value: boolean) {
  if (value === workspace.showTrash.value) return
  if (!(await ensureSavedBeforeChange())) return
  await workspace.setTrash(value)
}

async function onOpenDocument(id: string) {
  if (!(await ensureSavedBeforeChange())) return
  await workspace.openDocument(id)
}

async function onCreateDocument() {
  if (!(await ensureSavedBeforeChange())) return
  await workspace.createNewDocument()
}

async function onRestoreDocument(id: string) {
  if (!(await ensureSavedBeforeChange())) return
  await workspace.restoreDocumentById(id)
  await refreshTotalWords()
}

async function onPurgeDocument(id: string) {
  if (!(await ensureSavedBeforeChange())) return
  await workspace.purgeDocumentById(id)
  await refreshTotalWords()
}

function onEditorReady(adapter: EditorAdapter) {
  editor.value = adapter
}

function onEditorUpdate() {
  autoSave.markDirty()
  liveWordCount.value = countWords(editor.value?.getText() ?? '')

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
  actionNotice.value = removed > 0 ? `已整理 ${removed} 处空段落` : '没有需要整理的空白段落'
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
    editor.value.setImage(asset.relativePath, '')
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

  try {
    const preview = await prepareWriterImport(path)
    const converted = convertWriterImportChapters(preview)

    if (converted.warnings.length > 0) {
      const details = converted.warnings.slice(0, 10).join('\n')
      const more = converted.warnings.length > 10 ? `\n…共 ${converted.warnings.length} 条提示` : ''
      const confirmed = window.confirm(
        `以下内容可能无法完整导入：\n\n${details}${more}\n\n继续导入？`,
      )
      if (!confirmed) return
    }

    const result = await appendWriterImport({
      workId,
      chapters: converted.chapters,
    })

    await workspace.refresh()

    const first = result.documentIds[0]
    if (first) await workspace.openDocument(first)

    await refreshTotalWords()
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  }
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

async function openWorkSearchResult(documentId: string) {
  if (workspace.activeDocument.value?.id === documentId) return
  await workspace.openDocument(documentId)
}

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
      `恢复到版本 v${version.versionNumber}（${label}）？\n\n将替换${isCurrent ? '当前' : '该'}章节的标题与正文。\n恢复前会保存章节快照，并生成一个新的恢复版本。`,
    )
  ) {
    return
  }

  if (isCurrent) {
    await autoSave.flush()

    if (autoSave.isDirty.value) {
      versionError.value = '当前内容尚未保存成功，已取消恢复版本。'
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

async function copyConflictToNewDocument() {
  const document = workspace.activeDocument.value
  const content = editor.value?.getJSON() as unknown as Record<string, unknown> | undefined
  if (!document || !content) return

  try {
    const created = await createDocument({
      workId,
      title: `${document.title}（冲突副本）`,
      folderId: document.folderId,
      contentJson: content,
    })
    await workspace.refresh()
    await workspace.openDocument(created.id)
    await refreshTotalWords()
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  }
}

async function onMoveChange(event: Event) {
  const document = workspace.activeDocument.value
  if (!document) return

  const value = (event.target as HTMLSelectElement).value
  await workspace.moveDocumentToFolder(document.id, value || null)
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
  if (workspace.activeDocument.value?.id === document.id) {
    if (!(await ensureSavedBeforeChange())) return
  }

  chapterExportTarget.value = document
  chapterExportError.value = null
  chapterExportOpen.value = true
}

/** 顶部导出：打开多选章节合并导出，默认选中当前章节。 */
async function onExportCurrentChapter() {
  const document = workspace.activeDocument.value
  if (document) await openMergeExport(document)
}

/** 打开多选章节合并导出；默认选中右键章节或当前章节。 */
async function openMergeExport(document?: DocumentSummary) {
  if (!workId) return

  const initial = document ?? workspace.activeDocument.value

  if (initial && workspace.activeDocument.value?.id === initial.id) {
    if (!(await ensureSavedBeforeChange())) return
  }

  try {
    const [tree, folders] = await Promise.all([
      listDocumentTree(workId),
      listDocumentFolders(workId),
    ])
    const folderOrder = new Map(folders.map((folder) => [folder.id, folder.sortOrder]))

    mergeExportChapters.value = [...tree].sort((a, b) => compareChapterOrder(a, b, folderOrder))
    mergeExportFolders.value = folders
    mergeExportInitialIds.value = initial ? [initial.id] : []
    mergeExportError.value = null
    mergeExportOpen.value = true
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  }
}

function closeMergeExport() {
  if (mergeExportSaving.value) return
  mergeExportOpen.value = false
}

async function submitMergeExport(payload: {
  ids: string[]
  format: MergeChapterExportFormat
  filename: string
}) {
  if (mergeExportSaving.value) return

  const selected = new Set(payload.ids)
  const chapters = mergeExportChapters.value.filter((chapter) => selected.has(chapter.id))

  if (chapters.length === 0) {
    mergeExportError.value = '请至少选择一个章节。'
    return
  }

  mergeExportSaving.value = true
  mergeExportError.value = null

  try {
    const prepared = await prepareMergeChapterExport(chapters, payload.format)

    if (prepared.warnings.length > 0) {
      const details = prepared.warnings.slice(0, 10).join('\n')
      const more = prepared.warnings.length > 10 ? `\n…共 ${prepared.warnings.length} 条提示` : ''
      if (!window.confirm(`导出前请注意：\n\n${details}${more}\n\n继续导出？`)) return
    }

    const path = await save({
      defaultPath: `${sanitizeFilename(payload.filename)}.${payload.format}`,
      filters:
        payload.format === 'md'
          ? [{ name: 'Markdown', extensions: ['md'] }]
          : [{ name: '文本文件', extensions: ['txt'] }],
    })

    if (!path) return

    await writeMergeChapterExport(path, payload.format, prepared.content)
    mergeExportOpen.value = false
  } catch (cause) {
    mergeExportError.value = toIpcError(cause).message
  } finally {
    mergeExportSaving.value = false
  }
}

function closeChapterExport() {
  if (chapterExportSaving.value) return
  chapterExportOpen.value = false
}

async function confirmChapterExport(payload: { filename: string; format: ChapterExportFormat }) {
  const target = chapterExportTarget.value
  if (!target || chapterExportSaving.value) return

  chapterExportError.value = null
  chapterExportSaving.value = true

  try {
    if (workspace.activeDocument.value?.id === target.id) {
      if (!(await commitTitle())) {
        chapterExportError.value = '标题尚未保存成功，已取消导出。'
        return
      }

      await autoSave.flush()

      if (autoSave.isDirty.value) {
        chapterExportError.value = '正文尚未保存成功，已取消导出。'
        return
      }
    }

    const prepared = await prepareChapterExport(target.id, payload.format)

    if (prepared.warnings.length > 0) {
      const confirmed = window.confirm(
        `导出前请注意：\n\n${prepared.warnings.join('\n')}\n\n继续导出？`,
      )
      if (!confirmed) return
    }

    const isMarkdown = payload.format === 'md'
    const path = await save({
      defaultPath: `${sanitizeFilename(payload.filename)}${isMarkdown ? '.md' : '.txt'}`,
      filters: isMarkdown
        ? [{ name: 'Markdown', extensions: ['md'] }]
        : [{ name: '文本文件', extensions: ['txt'] }],
    })

    if (!path) return

    await writeChapterExport(path, payload.format, prepared.content)
    chapterExportOpen.value = false
  } catch (cause) {
    chapterExportError.value = toIpcError(cause).message
  } finally {
    chapterExportSaving.value = false
  }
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
  <section class="flex h-full min-h-0" :class="{ 'writer-focus-mode': focusMode }">
    <WriterSidebar
      v-if="!focusMode && sidebarOpen"
      :folders="workspace.folders.value"
      :documents="workspace.documents.value"
      :active-folder="workspace.activeFolder.value"
      :show-trash="workspace.showTrash.value"
      :active-document-id="workspace.activeDocument.value?.id ?? null"
      :loading="workspace.loading.value"
      :auto-locate="viewSettings.settings.value.autoLocateDocument"
      :search-query="workspace.query.value"
      @update:search-query="workspace.query.value = $event"
      @select-folder="onSelectFolder"
      @open-document="onOpenDocument"
      @create-document="onCreateDocument"
      @import-chapters="importChapters"
      @export-chapters="onExportCurrentChapter"
      @create-folder="workspace.createFolder"
      @rename-folder="workspace.renameFolder"
      @delete-folder="workspace.deleteFolder"
      @restore-document="onRestoreDocument"
      @purge-document="onPurgeDocument"
      @reorder-documents="workspace.reorderDocumentList"
      @export-document="onExportDocument"
      @rename-document="onRenameDocument"
      @merge-export-document="openMergeExport"
      @history-document="openChapterHistory"
      @delete-document="onDeleteDocument"
      @set-trash="onSetTrash"
    />

    <main class="flex min-w-0 flex-1 flex-col bg-canvas">
      <div v-if="workspace.error.value" class="px-6 pt-4">
        <ErrorBanner :message="workspace.error.value" />
      </div>
      <div v-if="actionError" class="px-6 pt-4">
        <ErrorBanner :message="actionError" />
      </div>
      <div v-if="actionNotice" class="px-6 pt-4">
        <div class="rounded border border-line bg-surface-muted px-3 py-2 text-xs text-ink/60">
          {{ actionNotice }}
        </div>
      </div>

      <div
        v-if="!workspace.activeDocument.value && !focusMode"
        class="flex h-10 shrink-0 items-center gap-2 border-b border-line px-4 text-xs"
      >
        <button
          type="button"
          class="rounded px-1.5 py-0.5 text-ink/55 transition hover:bg-surface-muted hover:text-ink"
          title="返回码字台"
          @click="goToDesk"
        >
          ← 码字台
        </button>
        <span class="text-ink/20">/</span>
        <span class="truncate text-ink/60">{{ workTitle }}</span>
        <span class="mx-1 h-4 w-px bg-line" />
        <button
          type="button"
          class="rounded px-1.5 py-0.5 text-ink/55 transition hover:bg-surface-muted hover:text-ink"
          title="显示 / 隐藏目录"
          @click="toggleSidebar"
        >
          ☰ 目录
        </button>
        <span class="mx-1 h-4 w-px bg-line" />
        <button
          type="button"
          class="rounded px-1.5 py-0.5 text-ink/55 transition hover:bg-surface-muted hover:text-ink"
          title="更多写作设置"
          @click="openSettings('display')"
        >
          更多
        </button>
      </div>

      <template v-if="workspace.activeDocument.value">
        <WriterToolbar
          v-if="!focusMode"
          :editor="editor"
          :tick="toolbarTick"
          @insert-image="insertImage"
        >
          <template #start>
            <button
              type="button"
              class="mr-1 flex h-7 shrink-0 items-center gap-1 rounded px-1.5 text-[11px] text-ink/55 transition hover:bg-surface-muted hover:text-ink"
              title="返回码字台"
              @click="goToDesk"
            >
              ← 码字台
            </button>
            <button
              type="button"
              class="flex h-7 shrink-0 items-center gap-1 rounded px-1.5 text-[11px] text-ink/55 transition hover:bg-surface-muted hover:text-ink"
              title="显示 / 隐藏目录"
              @click="toggleSidebar"
            >
              ☰ 目录
            </button>
            <span class="max-w-40 truncate text-[11px] font-medium text-ink/70" :title="workTitle">
              {{ workTitle }}
            </span>
            <span class="mx-1 h-4 w-px shrink-0 bg-line" />
          </template>

          <template #end>
            <select
              class="h-7 rounded border border-line bg-canvas px-1.5 text-[11px] text-ink/65 outline-none"
              :value="workspace.activeDocument.value.folderId ?? ''"
              title="移动文档"
              @change="onMoveChange"
            >
              <option value="">未分组</option>
              <option v-for="folder in workspace.folders.value" :key="folder.id" :value="folder.id">
                {{ folder.name }}
              </option>
            </select>

            <span class="mx-1 h-4 w-px bg-line" />

            <button
              type="button"
              class="h-7 rounded px-2 text-[11px] transition"
              :class="
                workSearchOpen
                  ? 'bg-surface-muted text-ink'
                  : 'text-ink/55 hover:bg-surface-muted hover:text-ink'
              "
              title="全文搜索"
              @click="toggleWorkSearch"
            >
              搜索
            </button>
            <button
              type="button"
              class="h-7 rounded px-2 text-[11px] transition"
              :class="
                findOpen
                  ? 'bg-surface-muted text-ink'
                  : 'text-ink/55 hover:bg-surface-muted hover:text-ink'
              "
              title="查找替换"
              @click="toggleFindReplace"
            >
              查找
            </button>
            <button
              type="button"
              class="h-7 rounded px-2 text-[11px] text-ink/55 transition hover:bg-surface-muted hover:text-ink"
              title="章节历史"
              @click="toggleVersions"
            >
              章节历史
            </button>
            <button
              type="button"
              class="h-7 rounded px-2 text-[11px] transition"
              :class="
                settingsOpen && settingsTab === 'font'
                  ? 'bg-surface-muted text-ink'
                  : 'text-ink/55 hover:bg-surface-muted hover:text-ink'
              "
              title="字体设置"
              @click="openSettings('font')"
            >
              字体
            </button>
            <button
              type="button"
              class="h-7 rounded px-2 text-[11px] text-ink/55 transition hover:bg-surface-muted hover:text-ink"
              title="一键排版"
              @click="tidyParagraphs"
            >
              排版
            </button>
            <button
              type="button"
              class="h-7 rounded px-2 text-[11px] transition"
              :class="
                settingsOpen && settingsTab !== 'font'
                  ? 'bg-surface-muted text-ink'
                  : 'text-ink/55 hover:bg-surface-muted hover:text-ink'
              "
              title="更多写作设置"
              @click="openSettings('display')"
            >
              更多
            </button>
            <button
              type="button"
              class="h-7 rounded px-2 text-[11px] text-danger/80 transition hover:bg-danger-soft hover:text-danger"
              @click="deleteCurrentDocument"
            >
              删除
            </button>
          </template>
        </WriterToolbar>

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
            @selection-change="toolbarTick += 1"
            @blur="onEditorBlur"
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
            @update:tab="settingsTab = $event"
            @update:view="viewSettings.update"
            @update:typography="typography.update"
            @import-font="importFont"
            @delete-font="deleteFont"
            @toggle-typewriter="toggleTypewriterMode"
            @toggle-focus="toggleFocusMode"
            @reset="typography.reset"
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
          :typography-open="settingsOpen && settingsTab === 'layout'"
          :show-time="viewSettings.settings.value.showSystemTime"
          :current-time="currentTimeLabel"
          :show-speed="viewSettings.settings.value.showWordSpeed"
          :typed-words="typedWords"
          :speed="wordSpeed"
          :elapsed="elapsedLabel"
          @retry="autoSave.retry"
          @reload="reloadFromServer"
          @copy="copyConflictToNewDocument"
          @toggle-focus="toggleFocusMode"
          @toggle-typewriter="toggleTypewriterMode"
          @toggle-typography="openSettings('layout')"
        />
      </template>

      <div v-else class="flex min-h-0 flex-1">
        <div class="flex flex-1 flex-col items-center justify-center px-8 text-center">
          <svg
            viewBox="0 0 48 48"
            fill="none"
            stroke="currentColor"
            stroke-width="1.2"
            class="h-16 w-16 text-ink/10"
            aria-hidden="true"
          >
            <rect x="12" y="6" width="24" height="36" rx="2" />
            <path d="M18 16h12M18 22h12M18 28h8" />
          </svg>
          <p class="mt-4 text-sm text-ink/35">请新建或选择目录中的章节进行编辑</p>
          <button
            type="button"
            class="mt-3 rounded px-2 py-1 text-xs text-accent transition hover:bg-surface-muted"
            @click="onCreateDocument"
          >
            新建章节
          </button>
        </div>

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
          @update:tab="settingsTab = $event"
          @update:view="viewSettings.update"
          @update:typography="typography.update"
          @import-font="importFont"
          @delete-font="deleteFont"
          @toggle-typewriter="toggleTypewriterMode"
          @toggle-focus="toggleFocusMode"
          @reset="typography.reset"
          @close="settingsOpen = false"
        />
      </div>
    </main>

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
  </section>
</template>
