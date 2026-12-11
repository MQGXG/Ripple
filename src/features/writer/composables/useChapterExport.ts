import { ref } from 'vue'

import {
  exportChapterDocx,
  prepareChapterExport,
  writeChapterExport,
  type ChapterExportFormat,
} from '@/features/writer/services/chapterExport'
import { docxWarningNotice } from '@/features/writer/services/documentDocx'
import { save } from '@/platform/dialog'
import { toIpcError } from '@/services/ipc/invoke'
import type { DocumentSummary } from '@/types/app'

interface ChapterExportOptions {
  activeDocument: () => DocumentSummary | null
  ensureSaved: () => Promise<boolean>
  commitTitle: () => Promise<boolean>
  flushBody: () => Promise<void>
  isBodyDirty: () => boolean
  sanitizeFilename: (value: string) => string
  onNotice?: (message: string) => void
}

export interface ChapterExportPayload {
  filename: string
  format: ChapterExportFormat
}

/**
 * 单章导出：右键菜单打开时先落盘当前章节，确认导出前再确保标题与正文已保存。
 * 合并导出走 `useMergeExport`，两者只在「保存当前章节正文」这一步不同。
 */
export function useChapterExport(options: ChapterExportOptions) {
  const open = ref(false)
  const target = ref<DocumentSummary | null>(null)
  const saving = ref(false)
  const error = ref<string | null>(null)

  async function openExport(document: DocumentSummary) {
    if (options.activeDocument()?.id === document.id) {
      if (!(await options.ensureSaved())) return
    }

    target.value = document
    error.value = null
    open.value = true
  }

  function close() {
    if (saving.value) return
    open.value = false
  }

  async function confirm(payload: ChapterExportPayload) {
    const current = target.value
    if (!current || saving.value) return

    error.value = null
    saving.value = true

    try {
      if (options.activeDocument()?.id === current.id) {
        if (!(await options.commitTitle())) {
          error.value = '标题尚未保存成功，已取消导出。'
          return
        }

        await options.flushBody()

        if (options.isBodyDirty()) {
          error.value = '正文尚未保存成功，已取消导出。'
          return
        }
      }

      if (payload.format === 'docx') {
        const path = await save({
          defaultPath: `${options.sanitizeFilename(payload.filename)}.docx`,
          filters: [{ name: 'Word 文档', extensions: ['docx'] }],
        })

        if (!path) return

        const result = await exportChapterDocx({
          path,
          documentIds: [current.id],
          includeChapterTitles: true,
          headingOffset: 1,
        })

        open.value = false
        options.onNotice?.(`已导出到 ${result.path}${docxWarningNotice(result.warnings)}`)
        return
      }

      const prepared = await prepareChapterExport(current.id, payload.format)

      if (prepared.warnings.length > 0) {
        const confirmed = window.confirm(
          `导出前请注意：\n\n${prepared.warnings.join('\n')}\n\n继续导出？`,
        )
        if (!confirmed) return
      }

      const isMarkdown = payload.format === 'md'
      const path = await save({
        defaultPath: `${options.sanitizeFilename(payload.filename)}${isMarkdown ? '.md' : '.txt'}`,
        filters: isMarkdown
          ? [{ name: 'Markdown', extensions: ['md'] }]
          : [{ name: '文本文件', extensions: ['txt'] }],
      })

      if (!path) return

      await writeChapterExport(path, payload.format, prepared.content)
      open.value = false
    } catch (cause) {
      error.value = toIpcError(cause).message
    } finally {
      saving.value = false
    }
  }

  return { open, target, saving, error, openExport, close, confirm }
}
