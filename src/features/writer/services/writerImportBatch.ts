import type {
  WriterImportFinishResult,
  WriterImportPreview,
  WriterImportPreviewChapter,
} from '@/types/app'

import {
  convertWriterImportChapters,
  subscribeWriterImportProgress,
  WriterImportCancelledError,
} from './writerImport'
import {
  beginWriterImport,
  cancelWriterImport,
  finishWriterImport,
  readWriterImportBatch,
  stageWriterImportBatch,
} from './writerWorks'

const READ_BATCH_SIZE = 50

export interface WriterImportBatchOptions {
  workId?: string
  onProgress?: (completed: number, total: number) => void
  onPhase?: (phase: 'reading' | 'staging' | 'finishing') => void
  isCancelled?: () => boolean
  confirmWarnings?: (warnings: string[]) => boolean | Promise<boolean>
}

export interface WriterImportBatchResult extends WriterImportFinishResult {
  warnings: string[]
}

/**
 * 分批导入整本书：
 * begin → read_batch → TipTap 转换 → stage_batch → finish。
 * 任一批失败或取消都会清理会话。
 */
export async function importWriterBook(
  path: string,
  options: WriterImportBatchOptions = {},
): Promise<WriterImportBatchResult | null> {
  options.onPhase?.('reading')
  const session = await beginWriterImport(path, options.workId)
  let sessionOpen = true
  const warnings = [...session.warnings]

  try {
    let offset = 0
    options.onProgress?.(0, session.totalChapters)

    while (offset < session.totalChapters) {
      if (options.isCancelled?.()) {
        throw new WriterImportCancelledError()
      }

      options.onPhase?.('reading')
      const batch = await readWriterImportBatch(session.sessionId, offset, READ_BATCH_SIZE)

      if (batch.length === 0) {
        break
      }

      const preview: WriterImportPreview = {
        title: session.title,
        author: session.author,
        description: session.description,
        format: session.format,
        chapters: batch.map(toPreviewChapter),
        warnings: [],
      }
      const converted = await convertWriterImportChapters(preview, {
        onProgress: (completed) => {
          options.onProgress?.(Math.min(offset + completed, session.totalChapters), session.totalChapters)
        },
        isCancelled: options.isCancelled,
      })

      if (options.isCancelled?.()) {
        throw new WriterImportCancelledError()
      }

      options.onPhase?.('staging')
      await stageWriterImportBatch(session.sessionId, converted.chapters)
      warnings.push(...converted.warnings)
      offset += batch.length
      options.onProgress?.(Math.min(offset, session.totalChapters), session.totalChapters)
    }

    if (warnings.length > 0 && options.confirmWarnings) {
      const confirmed = await options.confirmWarnings(warnings)

      if (!confirmed) {
        await cancelWriterImport(session.sessionId).catch(() => {})
        sessionOpen = false
        return null
      }
    }

    if (options.isCancelled?.()) {
      throw new WriterImportCancelledError()
    }

    options.onPhase?.('finishing')
    const stopProgress = await subscribeWriterImportProgress(({ processed, total }) => {
      options.onProgress?.(processed, total)
    })
    const result = await finishWriterImport({
      sessionId: session.sessionId,
      title: session.title,
      author: session.author,
      description: session.description,
    }).finally(stopProgress)

    sessionOpen = false
    return { ...result, warnings }
  } finally {
    if (sessionOpen) {
      await cancelWriterImport(session.sessionId).catch(() => {})
    }
  }
}

function toPreviewChapter(chapter: WriterImportPreviewChapter): WriterImportPreview['chapters'][number] {
  return {
    title: chapter.title,
    text: chapter.text,
    volumeTitle: chapter.volumeTitle,
  }
}
