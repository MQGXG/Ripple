import { ref } from 'vue'

import {
  convertWriterImportChapters,
  subscribeWriterImportProgress,
  WriterImportCancelledError,
} from '@/features/writer/services/writerImport'
import { appendWriterImport, prepareWriterImport } from '@/features/writer/services/writerWorks'
import { toIpcError } from '@/services/ipc/invoke'

interface AppendImportOptions {
  workId: () => string
  refresh: () => Promise<void>
  openDocument: (id: string) => Promise<void>
  refreshWords: () => Promise<void>
  onError: (message: string) => void
  onNotice: (message: string) => void
}

/** 把整本书追加到当前作品；显示转换进度并支持取消。 */
export function useAppendImport(options: AppendImportOptions) {
  const importing = ref(false)
  const cancelled = ref(false)
  const status = ref('正在导入章节…')

  async function append(path: string) {
    if (importing.value) return

    const workId = options.workId()
    if (!workId) return

    importing.value = true
    cancelled.value = false
    status.value = '正在解析文件…'

    try {
      const preview = await prepareWriterImport(path)
      const converted = await convertWriterImportChapters(preview, {
        onProgress: (completed, total) => {
          status.value = `正在转换章节 ${completed} / ${total}`
        },
        isCancelled: () => cancelled.value,
      })

      if (cancelled.value) {
        throw new WriterImportCancelledError()
      }

      if (converted.warnings.length > 0) {
        const details = converted.warnings.slice(0, 10).join('\n')
        const more =
          converted.warnings.length > 10 ? `\n…共 ${converted.warnings.length} 条提示` : ''
        const confirmed = window.confirm(
          `以下内容可能无法完整导入：\n\n${details}${more}\n\n继续导入？`,
        )
        if (!confirmed) return
      }

      status.value = '正在创建章节…'
      const stopProgress = await subscribeWriterImportProgress(({ processed, total }) => {
        status.value = `正在创建章节 ${processed} / ${total}`
      })
      const result = await appendWriterImport({
        workId,
        chapters: converted.chapters,
        sourcePath: path,
      }).finally(stopProgress)

      await options.refresh()

      const first = result.documentIds[0]
      if (first) await options.openDocument(first)

      await options.refreshWords()
    } catch (cause) {
      if (cause instanceof WriterImportCancelledError) {
        options.onNotice('已取消导入')
      } else {
        options.onError(toIpcError(cause).message)
      }
    } finally {
      importing.value = false
      status.value = '正在导入章节…'
    }
  }

  function cancel() {
    cancelled.value = true
  }

  return { importing, status, append, cancel }
}
