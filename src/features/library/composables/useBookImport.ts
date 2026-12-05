import { onMounted, onUnmounted, ref } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import type { UnlistenFn } from '@tauri-apps/api/event'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand, toIpcError } from '@/services/ipc/invoke'
import { onTaskProgress } from '@/services/ipc/events'
import { BookImportResultSchema } from '@/services/ipc/schemas'

/**
 * 书籍导入的共用逻辑：文件对话框、IPC、进度事件与错误归一化。
 * 导入成功后调用 onImported 让页面刷新自己的数据。
 */
export function useBookImport(onImported?: () => Promise<void> | void) {
  const importing = ref(false)
  const importStage = ref<string | null>(null)
  const error = ref<string | null>(null)
  let unlistenProgress: UnlistenFn | null = null

  async function importBook() {
    if (importing.value) return

    importing.value = true
    importStage.value = null
    error.value = null

    try {
      const selected = await open({
        multiple: false,
        directory: false,
        filters: [{ name: '书籍', extensions: ['epub', 'pdf', 'txt', 'md'] }],
      })
      const path = Array.isArray(selected) ? selected[0] : selected

      if (!path) return

      const rawBook = await invokeCommand<unknown>(Commands.booksImport, { path })
      const result = BookImportResultSchema.parse(rawBook)

      importStage.value = `已导入《${result.book.title}》`
      await onImported?.()
    } catch (cause) {
      const ipcError = toIpcError(cause)
      error.value =
        ipcError.code === 'BOOK_ALREADY_IMPORTED'
          ? ipcError.message
          : `导入失败：${ipcError.message}`
    } finally {
      importing.value = false
    }
  }

  onMounted(() => {
    void onTaskProgress((payload) => {
      if (payload.kind === 'book_import' && payload.message) {
        importStage.value = payload.message
      }
    }).then((unlisten) => {
      unlistenProgress = unlisten
    })
  })

  onUnmounted(() => {
    unlistenProgress?.()
  })

  return { importing, importStage, error, importBook }
}
