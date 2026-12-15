<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'

import { notify } from '@/composables/useNotice'
import ErrorBanner from '@/components/ui/ErrorBanner.vue'
import { isOverFileDropZone } from '@/composables/useFileDropZone'
import { useScrollBatch } from '@/composables/useScrollBatch'
import WriterGroupChip from '@/features/writer/components/WriterGroupChip.vue'
import WriterWorkCard from '@/features/writer/components/WriterWorkCard.vue'
import WriterWorkRow from '@/features/writer/components/WriterWorkRow.vue'
import WriterDeskTabs from '@/features/writer/components/WriterDeskTabs.vue'
import WriterWorkDialog, {
  type WriterWorkFormValue,
} from '@/features/writer/components/WriterWorkDialog.vue'
import WriterImportOverlay from '@/features/writer/components/WriterImportOverlay.vue'
import WriterWorkExportDialog, {
  type WriterWorkExportMode,
  type WriterWorkExportOptions,
} from '@/features/writer/components/WriterWorkExportDialog.vue'
import WriterNavIcon from '@/features/writer/components/WriterNavIcon.vue'
import WriterWorkGroupDialog from '@/features/writer/components/WriterWorkGroupDialog.vue'
import WriterWorkGroupPicker from '@/features/writer/components/WriterWorkGroupPicker.vue'
import { useDeskLayout } from '@/features/writer/composables/useDeskLayout'
import {
  clearWriterWorkCover,
  createWriterWork,
  deleteWriterWork,
  listWriterWorks,
  moveWriterWorkToGroup,
  purgeWriterWork,
  restoreWriterWork,
  setWriterWorkCover,
  setWriterWorkHidden,
  updateWriterWork,
} from '@/features/writer/services/writerWorks'
import {
  createWriterWorkGroup,
  deleteWriterWorkGroup,
  listWriterWorkGroups,
  renameWriterWorkGroup,
  setWriterWorkGroupHidden,
} from '@/features/writer/services/writerWorkGroups'
import { runBatchSequential } from '@/features/writer/services/batch'
import { importWriterBook } from '@/features/writer/services/writerImportBatch'
import { WriterImportCancelledError } from '@/features/writer/services/writerImport'
import {
  exportWriterWork,
  exportWriterWorkDocx,
  exportWriterWorkEpub,
  exportWriterWorkFolder,
} from '@/features/writer/services/workExport'
import { open as openDialog } from '@/platform/dialog'
import { onFileDrop } from '@/platform/dragDrop'
import type { UnlistenFn } from '@/platform/events'
import { toIpcError } from '@/services/ipc/invoke'
import type { WriterWork, WriterWorkGroup } from '@/types/app'

const router = useRouter()

const activeWorks = ref<WriterWork[]>([])
const deletedWorks = ref<WriterWork[]>([])
const groups = ref<WriterWorkGroup[]>([])
const loading = ref(false)
const error = ref<string | null>(null)
const view = ref<'desk' | 'trash'>('desk')
const { layout, setLayout } = useDeskLayout()
const showHidden = ref(false)
const activeGroupId = ref<string>('all')
const sortMode = ref<'default' | 'updated' | 'created' | 'title'>('default')
const moreOpen = ref(false)
const importing = ref(false)
const importCancelled = ref(false)
const importStatus = ref('正在导入作品…')
const dragActive = ref(false)
const scrollBody = ref<HTMLElement | null>(null)
const batchSentinel = ref<HTMLElement | null>(null)
let dragUnlisten: UnlistenFn | null = null

const IMPORT_EXTENSIONS = ['.md', '.markdown', '.txt', '.epub', '.docx']

const selectMode = ref(false)
const selectedIds = ref<string[]>([])
const batchPending = ref(false)

const dialogOpen = ref(false)
const dialogMode = ref<'create' | 'edit'>('create')
const editingWork = ref<WriterWork | null>(null)
const saving = ref(false)
const formError = ref<string | null>(null)

const groupDialogOpen = ref(false)
const editingGroup = ref<WriterWorkGroup | null>(null)
const groupSaving = ref(false)
const groupError = ref<string | null>(null)

const exportDialogOpen = ref(false)
const exportWorkTarget = ref<WriterWork | null>(null)
const exportSaving = ref(false)
const exportError = ref<string | null>(null)

const pickerOpen = ref(false)
const pickerTarget = ref<'single' | 'batch'>('single')
const pickerWorkId = ref<string | null>(null)
const pickerCurrentGroupId = ref<string | null>(null)
const pickerSaving = ref(false)
const pickerError = ref<string | null>(null)

const selectedSet = computed(() => new Set(selectedIds.value))
const visibleGroups = computed(() =>
  groups.value.filter((group) => showHidden.value || !group.hiddenAt),
)
const activeGroup = computed(
  () => groups.value.find((group) => group.id === activeGroupId.value) ?? null,
)
const hiddenGroupIds = computed(
  () => new Set(groups.value.filter((group) => group.hiddenAt).map((group) => group.id)),
)

/** 隐藏分组同时隐藏其组内作品；开启「显示隐藏」后一起恢复显示。 */
const visibleWorks = computed(() =>
  activeWorks.value.filter((work) => {
    if (showHidden.value) return true
    if (work.hiddenAt) return false
    return !work.groupId || !hiddenGroupIds.value.has(work.groupId)
  }),
)

const ungroupedCount = computed(
  () => visibleWorks.value.filter((work) => !work.groupId).length,
)

const groupCounts = computed(() => {
  const counts = new Map<string, number>()

  for (const work of visibleWorks.value) {
    if (!work.groupId) continue
    counts.set(work.groupId, (counts.get(work.groupId) ?? 0) + 1)
  }

  return counts
})

const groupCountsRecord = computed(() => Object.fromEntries(groupCounts.value))

const displayedWorks = computed(() => {
  if (view.value === 'trash') {
    return sortWorks(deletedWorks.value)
  }

  const filtered =
    activeGroupId.value === 'all'
      ? visibleWorks.value
      : activeGroupId.value === 'ungrouped'
        ? visibleWorks.value.filter((work) => !work.groupId)
        : visibleWorks.value.filter((work) => work.groupId === activeGroupId.value)

  return sortWorks(filtered)
})

const batchTotal = computed(() => displayedWorks.value.length)

const { shownCount, hasMore, loadMore } = useScrollBatch({
  total: () => batchTotal.value,
  resetKey: () =>
    `${view.value}|${layout.value}|${activeGroupId.value}|${sortMode.value}|${showHidden.value}|${selectMode.value}`,
  sentinel: batchSentinel,
  root: scrollBody,
})

const visibleWorksList = computed(() => displayedWorks.value.slice(0, shownCount.value))

onMounted(() => {
  void load()
  void setupDragDrop()
})

onUnmounted(() => {
  dragUnlisten?.()
  dragUnlisten = null
})

async function setupDragDrop() {
  try {
    dragUnlisten = await onFileDrop((event) => {
      if (event.type === 'enter' || event.type === 'over') {
        // 指针位于作品弹窗封面等局部拖放区时，不显示整页“松开导入作品”遮罩。
        dragActive.value = event.position ? !isOverFileDropZone(event.position) : true
        return
      }

      if (event.type === 'leave') {
        dragActive.value = false
        return
      }

      if (event.type === 'drop') {
        dragActive.value = false

        // 落在局部拖放区的文件由该区域自行处理，不再当作作品导入。
        if (event.position && isOverFileDropZone(event.position)) return

        const paths = event.paths.filter(isImportFile)

        if (paths.length > 0) {
          void importPaths(paths)
        } else {
          error.value = '只支持拖入 .md / .markdown / .txt / .epub / .docx 文件。'
        }
      }
    })
  } catch {
    // 拖拽导入是增强能力；窗口 API 不可用时不影响码字台其他操作。
  }
}

function isImportFile(path: string): boolean {
  const lower = path.toLowerCase()
  return IMPORT_EXTENSIONS.some((extension) => lower.endsWith(extension))
}

function baseName(path: string): string {
  const name = path.split(/[\\/]/).pop() ?? path
  return name.replace(/\.(md|markdown|txt|epub|docx)$/i, '')
}

async function chooseImportFiles() {
  moreOpen.value = false
  const paths = await openDialog({
    multiple: true,
    filters: [{ name: 'Markdown / 文本 / 电子书 / Word', extensions: ['md', 'markdown', 'txt', 'epub', 'docx'] }],
  })

  if (!paths) return
  await importPaths(Array.isArray(paths) ? paths : [paths])
}

async function importPaths(paths: string[]) {
  if (importing.value) return

  importing.value = true
  importCancelled.value = false
  importStatus.value = '正在导入作品…'
  error.value = null
  let imported = 0
  let importedChapters = 0
  let warnings = 0
  const failures: string[] = []

  try {
    for (const path of paths) {
      if (importCancelled.value) break

      const label = baseName(path)

      try {
        importStatus.value = '正在解析文件…'
        let phase: 'reading' | 'staging' | 'finishing' = 'reading'
        const result = await importWriterBook(path, {
          onProgress: (completed, total) => {
            importStatus.value =
              phase === 'finishing'
                ? `正在创建章节 ${completed} / ${total}`
                : `正在转换章节 ${completed} / ${total}`
          },
          onPhase: (next) => {
            phase = next
            if (next === 'staging') importStatus.value = '正在暂存章节…'
            if (next === 'finishing') importStatus.value = '正在创建作品与章节…'
          },
          isCancelled: () => importCancelled.value,
        })

        if (!result) {
          importCancelled.value = true
          break
        }

        warnings += result.warnings.length

        if (activeGroupId.value !== 'all' && activeGroupId.value !== 'ungrouped') {
          await moveWriterWorkToGroup(result.workId, activeGroupId.value).catch(() => {})
        }

        imported += 1
        importedChapters += result.chapters
      } catch (cause) {
        if (cause instanceof WriterImportCancelledError) {
          break
        }

        failures.push(`${label}：${messageOf(cause)}`)
      }
    }

    await load()

    if (importCancelled.value) {
      notify.info(
        imported > 0
          ? `已取消导入，已完成 ${imported} 个作品、${importedChapters} 章`
          : '已取消导入',
      )
    } else if (imported > 0) {
      let message = `已导入 ${imported} 个作品，共 ${importedChapters} 章`
      if (warnings > 0) {
        message += `；${warnings} 处格式可能丢失`
      }
      notify.success(message, { duration: 5000 })
    }

    if (failures.length > 0) {
      error.value = failures.join('；')
    }
  } finally {
    importing.value = false
    importStatus.value = '正在导入作品…'
  }
}

async function load() {
  loading.value = true
  error.value = null

  try {
    const [active, deleted, nextGroups] = await Promise.all([
      listWriterWorks(false, true),
      listWriterWorks(true, true),
      listWriterWorkGroups(true),
    ])
    activeWorks.value = active
    deletedWorks.value = deleted
    groups.value = nextGroups
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

function sortWorks(works: WriterWork[]): WriterWork[] {
  const sorted = [...works]

  switch (sortMode.value) {
    case 'updated':
      return sorted.sort((a, b) => b.updatedAt.localeCompare(a.updatedAt))
    case 'created':
      return sorted.sort((a, b) => b.createdAt.localeCompare(a.createdAt))
    case 'title':
      return sorted.sort((a, b) => a.title.localeCompare(b.title, 'zh-CN'))
    default:
      return sorted.sort(
        (a, b) =>
          a.sortOrder - b.sortOrder || a.createdAt.localeCompare(b.createdAt),
      )
  }
}

watch([layout, sortMode, activeGroupId], () => {
  if (scrollBody.value) scrollBody.value.scrollTop = 0
})

function openWork(id: string) {
  if (view.value === 'trash' || selectMode.value) return
  void router.push({ name: 'writer-work', params: { workId: id } })
}

function groupName(work: WriterWork): string | null {
  if (!work.groupId) return null
  return groups.value.find((group) => group.id === work.groupId)?.name ?? null
}

function openGroup(id: string) {
  activeGroupId.value = id
  clearSelection()
}

function openUngrouped() {
  activeGroupId.value = 'ungrouped'
  clearSelection()
}

function showAll() {
  activeGroupId.value = 'all'
  clearSelection()
}

function showDesk() {
  view.value = 'desk'
  activeGroupId.value = 'all'
  clearSelection()
  moreOpen.value = false
}

function showTrash() {
  view.value = 'trash'
  clearSelection()
  moreOpen.value = false
}

function openSortPage() {
  moreOpen.value = false
  void router.push({ name: 'writer-sort' })
}

function openCreate() {
  moreOpen.value = false
  dialogMode.value = 'create'
  editingWork.value = null
  formError.value = null
  dialogOpen.value = true
}

function openEdit(work: WriterWork) {
  dialogMode.value = 'edit'
  editingWork.value = work
  formError.value = null
  dialogOpen.value = true
}

async function submitWork(value: WriterWorkFormValue) {
  saving.value = true
  formError.value = null

  try {
    let work =
      dialogMode.value === 'create'
        ? await createWriterWork({
            title: value.title,
            author: value.author,
            description: value.description,
          })
        : await updateWriterWork({
            id: editingWork.value?.id ?? '',
            title: value.title,
            author: value.author,
            description: value.description,
          })

    let auxiliaryError: string | null = null

    if (
      dialogMode.value === 'create' &&
      activeGroupId.value !== 'all' &&
      activeGroupId.value !== 'ungrouped'
    ) {
      try {
        work = await moveWriterWorkToGroup(work.id, activeGroupId.value)
      } catch (cause) {
        auxiliaryError = `作品已保存，但移动分组失败：${messageOf(cause)}`
      }
    }

    let coverError: string | null = null

    try {
      if (value.coverSourcePath) {
        await setWriterWorkCover(work.id, value.coverSourcePath)
      } else if (value.clearCover) {
        await clearWriterWorkCover(work.id)
      }
    } catch (cause) {
      coverError = messageOf(cause)
    }

    dialogOpen.value = false
    await load()

    if (coverError) {
      error.value = `作品已保存，但封面更新失败：${coverError}`
    } else if (auxiliaryError) {
      error.value = auxiliaryError
    }
  } catch (cause) {
    formError.value = messageOf(cause)
  } finally {
    saving.value = false
  }
}

async function removeWork(work: WriterWork) {
  if (!window.confirm(`将「${work.title}」移入作品回收站？章节不会被删除。`)) return

  try {
    await deleteWriterWork(work.id)
    await load()
  } catch (cause) {
    error.value = messageOf(cause)
  }
}

async function restoreWork(id: string) {
  try {
    await restoreWriterWork(id)
    await load()
  } catch (cause) {
    error.value = messageOf(cause)
  }
}

async function purgeWork(work: WriterWork) {
  if (!window.confirm(`彻底删除「${work.title}」？章节、封面和版本都会删除，此操作不可恢复。`)) {
    return
  }

  try {
    await purgeWriterWork(work.id)
    await load()
  } catch (cause) {
    error.value = messageOf(cause)
  }
}

async function toggleWorkHidden(work: WriterWork) {
  try {
    await setWriterWorkHidden(work.id, !work.hiddenAt)
    await load()
  } catch (cause) {
    error.value = messageOf(cause)
  }
}

function openExportDialog(work: WriterWork) {
  exportWorkTarget.value = work
  exportError.value = null
  exportDialogOpen.value = true
}

async function submitExport(payload: {
  mode: WriterWorkExportMode
  options: WriterWorkExportOptions
}) {
  const { mode, options } = payload
  const work = exportWorkTarget.value
  if (!work) return

  exportSaving.value = true
  exportError.value = null
  error.value = null

  try {
    if (mode === 'docx') {
      const result = await exportWriterWorkDocx(work, options)
      if (!result) {
        exportDialogOpen.value = false
        return
      }

      exportDialogOpen.value = false
      let message = `已导出 ${result.chapters} 章到 ${result.path}`

      if (result.warnings.length > 0) {
        message += `；${result.warnings.length} 处格式可能丢失`
      }
      notify.success(message, { duration: 6000 })
      return
    }

    if (mode === 'epub') {
      const result = await exportWriterWorkEpub(work)
      if (!result) {
        exportDialogOpen.value = false
        return
      }

      exportDialogOpen.value = false
      let message = `已导出 ${result.chapters} 章到 ${result.path}`

      if (result.warnings.length > 0) {
        message += `；${result.warnings.length} 处格式可能丢失`
      }
      notify.success(message, { duration: 6000 })
      return
    }

    if (mode === 'single') {
      const result = await exportWriterWork(work)
      if (!result) {
        exportDialogOpen.value = false
        return
      }

      exportDialogOpen.value = false
      let message = `已导出 ${result.chapters} 章到 ${result.path}`

      if (result.warnings.length > 0) {
        message += `；${result.warnings.length} 处格式可能丢失`
      }
      notify.success(message, { duration: 6000 })
      return
    }

    const result = await exportWriterWorkFolder(work)
    if (!result) {
      exportDialogOpen.value = false
      return
    }

    exportDialogOpen.value = false
    let message = `已导出 ${result.files} 个文件到 ${result.directory}`

    if (result.warnings.length > 0) {
      message += `；${result.warnings.length} 处格式可能丢失`
    }
    notify.success(message, { duration: 6000 })
  } catch (cause) {
    exportError.value = messageOf(cause)
  } finally {
    exportSaving.value = false
  }
}

function openCreateGroup() {
  groupError.value = null
  editingGroup.value = null
  groupDialogOpen.value = true
}

function openRenameGroup(group: WriterWorkGroup) {
  groupError.value = null
  editingGroup.value = group
  groupDialogOpen.value = true
}

async function submitGroup(name: string) {
  groupSaving.value = true
  groupError.value = null

  try {
    if (editingGroup.value) {
      await renameWriterWorkGroup(editingGroup.value.id, name)
    } else {
      await createWriterWorkGroup(name)
    }

    groupDialogOpen.value = false
    await load()
  } catch (cause) {
    groupError.value = messageOf(cause)
  } finally {
    groupSaving.value = false
  }
}

async function toggleGroupHidden(group: WriterWorkGroup) {
  try {
    await setWriterWorkGroupHidden(group.id, !group.hiddenAt)
    if (!group.hiddenAt && activeGroupId.value === group.id) {
      activeGroupId.value = 'all'
    }
    await load()
  } catch (cause) {
    error.value = messageOf(cause)
  }
}

async function dissolveGroup(group: WriterWorkGroup) {
  if (!window.confirm(`解散分组「${group.name}」？作品会回到未分组。`)) return

  try {
    await deleteWriterWorkGroup(group.id)
    if (activeGroupId.value === group.id) {
      activeGroupId.value = 'all'
    }
    await load()
  } catch (cause) {
    error.value = messageOf(cause)
  }
}

function openMoveGroup(work: WriterWork) {
  pickerTarget.value = 'single'
  pickerWorkId.value = work.id
  pickerCurrentGroupId.value = work.groupId
  pickerError.value = null
  pickerOpen.value = true
}

function openBatchMove() {
  if (selectedIds.value.length === 0) return
  pickerTarget.value = 'batch'
  pickerWorkId.value = null
  pickerCurrentGroupId.value = null
  pickerError.value = null
  pickerOpen.value = true
}

async function createGroupFromPicker(name: string) {
  pickerSaving.value = true
  pickerError.value = null

  try {
    const group = await createWriterWorkGroup(name)
    await load()
    pickerSaving.value = false
    await pickGroup(group.id)
  } catch (cause) {
    pickerError.value = messageOf(cause)
    pickerSaving.value = false
  }
}

async function pickGroup(groupId: string | null) {
  pickerSaving.value = true
  pickerError.value = null

  try {
    let failed = 0

    if (pickerTarget.value === 'single' && pickerWorkId.value) {
      await moveWriterWorkToGroup(pickerWorkId.value, groupId)
    } else {
      failed = await runBatch((id) => moveWriterWorkToGroup(id, groupId))
    }

    pickerOpen.value = false
    clearSelection()
    await load()

    if (failed > 0) {
      error.value = `${failed} 部作品移动分组失败，请刷新后重试。`
    }
  } catch (cause) {
    pickerError.value = messageOf(cause)
  } finally {
    pickerSaving.value = false
  }
}

function closeGroupDialog() {
  groupDialogOpen.value = false
}

function toggleShowHidden() {
  showHidden.value = !showHidden.value
  moreOpen.value = false

  if (!showHidden.value && activeGroup.value?.hiddenAt) {
    activeGroupId.value = 'all'
  }
}

function toggleSelectMode() {
  moreOpen.value = false
  selectMode.value = !selectMode.value
  selectedIds.value = []
}

function toggleSelect(id: string) {
  selectedIds.value = selectedSet.value.has(id)
    ? selectedIds.value.filter((item) => item !== id)
    : [...selectedIds.value, id]
}

function clearSelection() {
  selectMode.value = false
  selectedIds.value = []
}

function runBatch(operation: (id: string) => Promise<unknown>): Promise<number> {
  return runBatchSequential([...selectedIds.value], operation)
}

async function batchHide() {
  if (selectedIds.value.length === 0) return
  batchPending.value = true

  try {
    const failed = await runBatch((id) => setWriterWorkHidden(id, true))
    clearSelection()
    await load()
    if (failed > 0) {
      error.value = `${failed} 部作品隐藏失败，请刷新后重试。`
    }
  } finally {
    batchPending.value = false
  }
}

async function batchDelete() {
  if (selectedIds.value.length === 0) return
  if (!window.confirm(`将选中的 ${selectedIds.value.length} 部作品移入回收站？章节不会被删除。`)) {
    return
  }

  batchPending.value = true

  try {
    const failed = await runBatch((id) => deleteWriterWork(id))
    clearSelection()
    await load()
    if (failed > 0) {
      error.value = `${failed} 部作品移入回收站失败，请刷新后重试。`
    }
  } finally {
    batchPending.value = false
  }
}

function messageOf(cause: unknown): string {
  return cause instanceof Error ? cause.message : toIpcError(cause).message
}
</script>

<template>
  <section class="flex h-full flex-col">
    <header class="flex flex-wrap items-center gap-x-6 gap-y-3 px-8 pb-4 pt-6">
      <div class="flex items-baseline gap-6">
        <WriterDeskTabs active="desk" />
      </div>

      <div class="ml-auto flex items-center gap-3">
        <select
          v-model="sortMode"
          class="h-7 rounded border border-line bg-canvas px-1.5 text-[11px] text-ink/60 outline-none"
          title="作品排序"
        >
          <option value="default">默认顺序</option>
          <option value="updated">最近更新</option>
          <option value="created">创建时间</option>
          <option value="title">名称</option>
        </select>

        <div class="flex items-center gap-1 rounded-lg border border-line bg-canvas p-1">
          <button
            type="button"
            class="flex h-6 w-6 items-center justify-center rounded-md transition"
            :class="
              layout === 'grid'
                ? 'bg-accent text-on-accent'
                : 'text-ink/45 hover:bg-surface-muted'
            "
            title="封面网格视图"
            aria-label="网格视图"
            :aria-pressed="layout === 'grid'"
            @click="setLayout('grid')"
          >
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" class="h-3.5 w-3.5">
              <rect x="4" y="4" width="6" height="6" rx="1" />
              <rect x="14" y="4" width="6" height="6" rx="1" />
              <rect x="4" y="14" width="6" height="6" rx="1" />
              <rect x="14" y="14" width="6" height="6" rx="1" />
            </svg>
          </button>
          <button
            type="button"
            class="flex h-6 w-6 items-center justify-center rounded-md transition"
            :class="
              layout === 'list'
                ? 'bg-accent text-on-accent'
                : 'text-ink/45 hover:bg-surface-muted'
            "
            title="列表视图"
            aria-label="列表视图"
            :aria-pressed="layout === 'list'"
            @click="setLayout('list')"
          >
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" class="h-3.5 w-3.5">
              <path d="M4 6h16M4 12h16M4 18h16" />
            </svg>
          </button>
        </div>

        <span class="flex items-center gap-1.5 text-xs text-ink/40" title="V1 数据只保存在本机">
          <span class="h-1.5 w-1.5 rounded-full bg-accent/60" />
          本地保存
        </span>

        <div class="relative">
          <button
            type="button"
            class="rounded px-2 py-1 text-xs text-ink/55 transition hover:bg-surface-muted hover:text-ink"
            @click="moreOpen = !moreOpen"
          >
            ⋯ 更多操作
          </button>

          <button
            v-if="moreOpen"
            type="button"
            class="fixed inset-0 z-20 cursor-default"
            aria-label="关闭菜单"
            @click="moreOpen = false"
          />
          <div
            v-if="moreOpen"
            class="absolute right-0 top-8 z-30 w-44 rounded-md border border-line bg-surface py-1 text-xs shadow-lg"
          >
            <template v-if="view === 'desk'">
              <button
                type="button"
                class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
                @click="openCreate"
              >
                新建作品
              </button>
              <button
                type="button"
                class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
                @click="chooseImportFiles"
              >
                导入书籍
              </button>
              <button
                type="button"
                class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
                @click="openSortPage"
              >
                作品排序
              </button>
              <button
                type="button"
                class="flex w-full items-center justify-between px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
                @click="toggleShowHidden"
              >
                <span>显示隐藏</span>
                <span v-if="showHidden" class="text-accent">✓</span>
              </button>
              <button
                type="button"
                class="flex w-full items-center justify-between px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
                @click="toggleSelectMode"
              >
                <span>{{ selectMode ? '退出批量' : '批量操作' }}</span>
                <span v-if="selectMode" class="text-accent">✓</span>
              </button>
              <button
                type="button"
                class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
                @click="showTrash"
              >
                作品回收站
              </button>
            </template>
            <button
              v-else
              type="button"
              class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
              @click="showDesk"
            >
              返回码字台
            </button>
          </div>
        </div>
      </div>
    </header>

    <div ref="scrollBody" class="min-h-0 flex-1 overflow-y-auto px-8 pb-10">
      <div v-if="error" class="mb-4">
        <ErrorBanner :message="error" />
      </div>

      <div
        v-if="view === 'trash'"
        class="mb-5 flex items-center gap-2 text-sm"
        data-writer-trash-header
      >
        <button
          type="button"
          class="flex items-center gap-1 rounded-md px-2 py-1 text-xs text-ink/60 transition hover:bg-surface-muted hover:text-ink"
          @click="showDesk"
        >
          <WriterNavIcon name="back" class="h-3.5 w-3.5" />
          返回码字台
        </button>
        <span class="text-ink/20">/</span>
        <h2 class="text-sm font-medium text-ink">作品回收站</h2>
        <span class="ui-numeric text-xs text-ink/40">{{ displayedWorks.length }} 部</span>
      </div>

      <div
        v-if="view === 'desk'"
        class="mb-5 flex flex-wrap items-center gap-2"
        data-writer-groups
      >
        <div
          class="flex min-w-0 flex-1 flex-wrap items-center gap-1.5"
          role="group"
          aria-label="作品分组"
        >
          <button
            type="button"
            class="ui-numeric inline-flex shrink-0 items-center gap-1.5 rounded-full border px-3 py-1.5 text-xs transition"
            :class="
              activeGroupId === 'all'
                ? 'border-accent/40 bg-accent/10 text-accent'
                : 'border-line text-ink/60 hover:border-accent/30 hover:text-ink'
            "
            :aria-pressed="activeGroupId === 'all'"
            @click="showAll"
          >
            全部
            <span
              class="text-[11px] tabular-nums"
              :class="activeGroupId === 'all' ? 'text-accent/70' : 'text-ink/35'"
            >
              {{ visibleWorks.length }}
            </span>
          </button>
          <button
            type="button"
            class="ui-numeric inline-flex shrink-0 items-center gap-1.5 rounded-full border px-3 py-1.5 text-xs transition"
            :class="
              activeGroupId === 'ungrouped'
                ? 'border-accent/40 bg-accent/10 text-accent'
                : 'border-line text-ink/60 hover:border-accent/30 hover:text-ink'
            "
            :aria-pressed="activeGroupId === 'ungrouped'"
            @click="openUngrouped"
          >
            未分组
            <span
              class="text-[11px] tabular-nums"
              :class="activeGroupId === 'ungrouped' ? 'text-accent/70' : 'text-ink/35'"
            >
              {{ ungroupedCount }}
            </span>
          </button>
          <WriterGroupChip
            v-for="group in visibleGroups"
            :key="group.id"
            :group="group"
            :count="groupCounts.get(group.id) ?? 0"
            :active="activeGroupId === group.id"
            @open="openGroup"
            @rename="openRenameGroup"
            @hide="toggleGroupHidden"
            @dissolve="dissolveGroup"
          />
        </div>
        <button
          type="button"
          class="shrink-0 rounded-full border border-dashed border-line px-3 py-1.5 text-xs text-ink/50 transition hover:border-accent/40 hover:text-accent"
          @click="openCreateGroup"
        >
          ＋ 新建分组
        </button>
      </div>

      <div
        v-if="selectMode"
        class="sticky top-0 z-10 mb-5 flex flex-wrap items-center gap-2 rounded border border-line bg-surface px-3 py-2 text-xs text-ink/60 shadow-sm"
      >
        <span>已选 {{ selectedIds.length }} 部作品</span>
        <button
          type="button"
          class="rounded px-2 py-1 text-ink/70 transition hover:bg-surface-muted hover:text-ink disabled:opacity-40"
          :disabled="selectedIds.length === 0 || batchPending"
          @click="openBatchMove"
        >
          移动到分组
        </button>
        <button
          type="button"
          class="rounded px-2 py-1 text-ink/70 transition hover:bg-surface-muted hover:text-ink disabled:opacity-40"
          :disabled="selectedIds.length === 0 || batchPending"
          @click="batchHide"
        >
          隐藏
        </button>
        <button
          type="button"
          class="rounded px-2 py-1 text-danger/80 transition hover:bg-danger-soft hover:text-danger disabled:opacity-40"
          :disabled="selectedIds.length === 0 || batchPending"
          @click="batchDelete"
        >
          移入回收站
        </button>
        <button
          type="button"
          class="ml-auto rounded px-2 py-1 text-ink/55 transition hover:bg-surface-muted hover:text-ink"
          @click="clearSelection"
        >
          取消
        </button>
      </div>

      <div v-if="loading" class="py-20 text-center text-sm text-ink/40">正在加载作品…</div>

      <template v-else>
        <p
          v-if="view === 'desk' && activeGroupId === 'all' && visibleWorks.length === 0 && visibleGroups.length === 0"
          class="mb-4 text-sm text-ink/45"
        >
          还没有作品。
        </p>

        <p
          v-else-if="view === 'desk' && activeGroupId === 'ungrouped' && displayedWorks.length === 0"
          class="mb-4 text-sm text-ink/45"
        >
          未分组下还没有作品。
        </p>

        <p
          v-else-if="
            view === 'desk' &&
            activeGroupId !== 'all' &&
            activeGroupId !== 'ungrouped' &&
            displayedWorks.length === 0
          "
          class="mb-4 text-sm text-ink/45"
        >
          这个分组还没有作品。
        </p>

        <div
          v-else-if="view === 'trash' && displayedWorks.length === 0"
          class="py-16 text-center text-sm text-ink/40"
        >
          作品回收站为空。
        </div>

        <template v-if="view === 'trash'">
          <div v-if="layout === 'grid'" class="cover-grid gap-x-6 gap-y-8">
            <WriterWorkCard
              v-for="work in visibleWorksList"
              :key="work.id"
              :work="work"
              deleted
              @restore="restoreWork"
              @purge="purgeWork"
            />
          </div>
          <div v-else class="space-y-2">
            <WriterWorkRow
              v-for="work in visibleWorksList"
              :key="work.id"
              :work="work"
              deleted
              @restore="restoreWork"
              @purge="purgeWork"
            />
          </div>
        </template>

        <template v-else>
          <div v-if="layout === 'grid'" class="cover-grid gap-x-6 gap-y-8">
            <button
              v-if="!selectMode"
              type="button"
              class="flex aspect-[3/4] flex-col items-center justify-center rounded-md border border-dashed border-line text-ink/35 transition hover:border-accent/60 hover:bg-surface-muted hover:text-accent"
              @click="openCreate"
            >
              <span class="text-4xl font-light leading-none">＋</span>
              <span class="mt-3 text-xs">新建作品</span>
            </button>

            <WriterWorkCard
              v-for="work in visibleWorksList"
              :key="work.id"
              :work="work"
              :group-name="activeGroupId === 'all' ? groupName(work) : null"
              :select-mode="selectMode"
              :selected="selectedSet.has(work.id)"
              @open="openWork"
              @edit="openEdit"
              @remove="removeWork"
              @hide="toggleWorkHidden"
              @export="openExportDialog"
              @move-group="openMoveGroup"
              @toggle-select="toggleSelect"
            />
          </div>

          <div v-else class="space-y-2">
            <button
              v-if="!selectMode"
              type="button"
              class="flex w-full items-center justify-center gap-2 rounded-xl border border-dashed border-line py-4 text-xs text-ink/35 transition hover:border-accent/60 hover:bg-surface-muted hover:text-accent"
              @click="openCreate"
            >
              <span class="text-lg leading-none">＋</span>
              新建作品
            </button>

            <WriterWorkRow
              v-for="work in visibleWorksList"
              :key="work.id"
              :work="work"
              :group-name="activeGroupId === 'all' ? groupName(work) : null"
              :select-mode="selectMode"
              :selected="selectedSet.has(work.id)"
              @open="openWork"
              @edit="openEdit"
              @remove="removeWork"
              @hide="toggleWorkHidden"
              @export="openExportDialog"
              @move-group="openMoveGroup"
              @toggle-select="toggleSelect"
            />
          </div>
        </template>

        <div v-if="hasMore" ref="batchSentinel" class="mt-6 flex justify-center">
          <button
            type="button"
            class="rounded-full border border-line bg-surface px-4 py-1.5 text-xs text-ink/45 transition hover:border-accent/40 hover:text-accent"
            @click="loadMore"
          >
            加载更多（{{ shownCount }} / {{ batchTotal }}）
          </button>
        </div>
      </template>
    </div>

    <WriterWorkDialog
      :open="dialogOpen"
      :mode="dialogMode"
      :work="editingWork"
      :saving="saving"
      :error="formError"
      @close="dialogOpen = false"
      @submit="submitWork"
    />

    <WriterWorkGroupDialog
      :open="groupDialogOpen"
      :group="editingGroup"
      :saving="groupSaving"
      :error="groupError"
      @close="closeGroupDialog"
      @submit="submitGroup"
    />

    <WriterWorkGroupPicker
      :open="pickerOpen"
      :groups="visibleGroups"
      :counts="groupCountsRecord"
      :ungrouped-count="ungroupedCount"
      :current-group-id="pickerCurrentGroupId"
      :saving="pickerSaving"
      :error="pickerError"
      @close="pickerOpen = false"
      @pick="pickGroup"
      @create="createGroupFromPicker"
    />

    <WriterWorkExportDialog
      :open="exportDialogOpen"
      :work="exportWorkTarget"
      :saving="exportSaving"
      :error="exportError"
      @close="exportDialogOpen = false"
      @submit="submitExport"
    />

    <div
      v-if="dragActive"
      class="pointer-events-none fixed inset-0 z-50 flex items-center justify-center bg-canvas/40 backdrop-blur-[2px]"
    >
      <div class="rounded-lg border border-dashed border-accent bg-surface px-8 py-6 text-center shadow-lg">
        <p class="text-sm font-medium text-ink">松开导入作品</p>
        <p class="mt-1 text-xs text-ink/50">支持 .md / .markdown / .txt / .epub / .docx</p>
      </div>
    </div>

    <WriterImportOverlay
      :open="importing"
      :status="importStatus"
      @cancel="importCancelled = true"
    />
  </section>
</template>
