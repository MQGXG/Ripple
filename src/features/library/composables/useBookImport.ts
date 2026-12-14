import { onMounted, onUnmounted, ref } from 'vue'
import { notify } from '@/composables/useNotice'
import { open } from '@/platform/dialog'
import type { UnlistenFn } from '@/platform/events'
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
  let disposed = false

  async function importPaths(paths: string[]) {
    if (importing.value || paths.length === 0) return

    importing.value = true
    importStage.value = null
    error.value = null
    let importedAny = false
    const importedTitles: string[] = []

    try {
      for (const [index, path] of paths.entries()) {
        importStage.value =
          paths.length > 1
            ? `正在导入 ${index + 1} / ${paths.length}…`
            : '正在导入…'

        const rawBook = await invokeCommand<unknown>(Commands.booksImport, { path })
        const result = BookImportResultSchema.parse(rawBook)
        importedAny = true
        importedTitles.push(result.book.title)
      }
    } catch (cause) {
      const ipcError = toIpcError(cause)
      error.value =
        ipcError.code === 'BOOK_ALREADY_IMPORTED'
          ? ipcError.message
          : `导入失败：${ipcError.message}`
    } finally {
      try {
        if (importedAny) await onImported?.()
      } finally {
        if (importedTitles.length > 0) {
          const summary =
            importedTitles.length === 1
              ? `已导入《${importedTitles[0]}》`
              : `已导入 ${importedTitles.length} 个文件`
          notify.success(error.value ? `${summary}，部分文件未导入` : summary, {
            duration: error.value ? 5000 : undefined,
          })
        }

        importStage.value = null
        importing.value = false
      }
    }
  }

  async function importBook() {
    if (importing.value) return

    const selected = await open({
      multiple: true,
      directory: false,
      filters: [{ name: '书籍', extensions: ['epub', 'pdf', 'txt', 'md', 'docx'] }],
    })
    const paths = (Array.isArray(selected) ? selected : selected ? [selected] : []).filter(
      (path): path is string => Boolean(path),
    )

    if (paths.length === 0) return

    await importPaths(paths)
  }

  onMounted(() => {
    void onTaskProgress((payload) => {
      if (importing.value && payload.kind === 'book_import' && payload.message) {
        importStage.value = payload.message
      }
    }).then((unlisten) => {
      // 订阅建立前组件已卸载时立即解绑，避免遗留事件监听。
      if (disposed) {
        unlisten()
        return
      }

      unlistenProgress = unlisten
    })
  })

  onUnmounted(() => {
    disposed = true
    unlistenProgress?.()
    unlistenProgress = null
  })

  return { importing, importStage, error, importBook, importPaths }
}
