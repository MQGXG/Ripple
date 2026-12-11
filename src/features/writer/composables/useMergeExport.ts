import { ref } from 'vue'

import {
  exportMergeChapterDocx,
  prepareMergeChapterExport,
  writeMergeChapterExport,
  type MergeChapterExportFormat,
} from '@/features/writer/services/chapterMergeExport'
import { docxWarningNotice } from '@/features/writer/services/documentDocx'
import { listDocumentFolders } from '@/features/writer/services/documentFolders'
import { listDocumentTree } from '@/features/writer/services/documents'
import { compareChapterOrder } from '@/features/writer/services/workExport'
import { save } from '@/platform/dialog'
import { toIpcError } from '@/services/ipc/invoke'
import type { DocumentFolder, DocumentSummary, DocumentTreeItem } from '@/types/app'

interface MergeExportOptions {
  workId: () => string
  activeDocument: () => DocumentSummary | null
  ensureSaved: () => Promise<boolean>
  sanitizeFilename: (value: string) => string
  onNotice?: (message: string) => void
}

export interface MergeExportPayload {
  ids: string[]
  format: MergeChapterExportFormat
  filename: string
}

export function useMergeExport(options: MergeExportOptions) {
  const open = ref(false)
  const chapters = ref<DocumentTreeItem[]>([])
  const folders = ref<DocumentFolder[]>([])
  const initialSelectedIds = ref<string[]>([])
  const saving = ref(false)
  const error = ref<string | null>(null)

  async function openMergeExport(document?: DocumentSummary) {
    const workId = options.workId()
    if (!workId) return

    const initial = document ?? options.activeDocument() ?? undefined

    if (initial && options.activeDocument()?.id === initial.id) {
      if (!(await options.ensureSaved())) return
    }

    try {
      const [tree, folderList] = await Promise.all([
        listDocumentTree(workId),
        listDocumentFolders(workId),
      ])
      const folderOrder = new Map(folderList.map((folder) => [folder.id, folder.sortOrder]))

      chapters.value = [...tree].sort((a, b) => compareChapterOrder(a, b, folderOrder))
      folders.value = folderList
      initialSelectedIds.value = initial ? [initial.id] : []
      error.value = null
      open.value = true
    } catch (cause) {
      error.value = toIpcError(cause).message
    }
  }

  function closeMergeExport() {
    if (!saving.value) open.value = false
  }

  async function submitMergeExport(payload: MergeExportPayload) {
    if (saving.value) return

    const selected = new Set(payload.ids)
    const selectedChapters = chapters.value.filter((chapter) => selected.has(chapter.id))

    if (selectedChapters.length === 0) {
      error.value = '请至少选择一个章节。'
      return
    }

    saving.value = true
    error.value = null

    try {
      if (payload.format === 'docx') {
        const path = await save({
          defaultPath: `${options.sanitizeFilename(payload.filename)}.docx`,
          filters: [{ name: 'Word 文档', extensions: ['docx'] }],
        })

        if (!path) return

        const volumeTitles = Object.fromEntries(
          folders.value
            .filter((folder) => folder.parentId === null)
            .map((folder) => [folder.id, folder.name]),
        )

        const result = await exportMergeChapterDocx({
          path,
          documentIds: selectedChapters.map((chapter) => chapter.id),
          volumeTitles,
          includeChapterTitles: true,
          headingOffset: 1,
        })

        open.value = false
        options.onNotice?.(`已导出到 ${result.path}${docxWarningNotice(result.warnings)}`)
        return
      }

      const prepared = await prepareMergeChapterExport(selectedChapters, payload.format)

      if (prepared.warnings.length > 0) {
        const details = prepared.warnings.slice(0, 10).join('\n')
        const more = prepared.warnings.length > 10 ? `\n…共 ${prepared.warnings.length} 条提示` : ''
        if (!window.confirm(`导出前请注意：\n\n${details}${more}\n\n继续导出？`)) {
          return
        }
      }

      const path = await save({
        defaultPath: `${options.sanitizeFilename(payload.filename)}.${payload.format}`,
        filters:
          payload.format === 'md'
            ? [{ name: 'Markdown', extensions: ['md'] }]
            : [{ name: '文本文件', extensions: ['txt'] }],
      })

      if (!path) return

      await writeMergeChapterExport(path, payload.format, prepared.content)
      open.value = false
    } catch (cause) {
      error.value = toIpcError(cause).message
    } finally {
      saving.value = false
    }
  }

  return {
    open,
    chapters,
    folders,
    initialSelectedIds,
    saving,
    error,
    openMergeExport,
    closeMergeExport,
    submitMergeExport,
  }
}
