import { watchEffect, type Ref } from 'vue'
import { useReaderStore, type ReaderStoreMode } from '../stores/readerStore'

interface ReaderStoreSyncOptions {
  bookId: Ref<string>
  bookTitle: () => string
  mode: Ref<ReaderStoreMode>
  percentage: Ref<number>
  label: Ref<string>
  loading: Ref<boolean>
  error: Ref<string | null>
}

/**
 * 把阅读器页面状态同步到跨组件只读 Store，并在页面卸载时重置。
 */
export function useReaderStoreSync(options: ReaderStoreSyncOptions) {
  const { bookId, bookTitle, mode, percentage, label, loading, error } = options
  const readerStore = useReaderStore()

  watchEffect(() => {
    readerStore.sync({
      bookId: bookId.value,
      bookTitle: bookTitle(),
      mode: mode.value,
      percentage: percentage.value,
      label: label.value,
      loading: loading.value,
      error: error.value,
    })
  })

  return { resetReaderStore: () => readerStore.reset() }
}
