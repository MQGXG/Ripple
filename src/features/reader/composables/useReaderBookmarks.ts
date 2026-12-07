import { ref } from 'vue'
import { toIpcError } from '@/services/ipc/invoke'
import type { Bookmark } from '@/types/app'
import {
  createBookmark,
  deleteBookmark,
  listBookmarks,
} from '../services/bookmarks'
import { parseReaderLocator } from '../services/readerUtils'
import type { ReaderLocator } from '../services/readerAdapter'

interface ReaderBookmarksOptions {
  bookId: { readonly value: string }
  currentLocator: () => ReaderLocator | null
  label: () => string
  applyLocator: (locator: ReaderLocator) => Promise<void>
}

/**
 * 书签的加载与增删改跳转。依赖通过选项注入，保持页面与数据访问解耦。
 */
export function useReaderBookmarks(options: ReaderBookmarksOptions) {
  const { bookId, currentLocator, label, applyLocator } = options
  const bookmarks = ref<Bookmark[]>([])
  const busy = ref(false)
  const error = ref<string | null>(null)

  async function load(): Promise<void> {
    try {
      bookmarks.value = await listBookmarks(bookId.value)
    } catch {
      bookmarks.value = []
    }
  }

  function reset(): void {
    bookmarks.value = []
  }

  async function add(): Promise<void> {
    if (busy.value) return

    const locator = currentLocator()
    if (!locator) return

    busy.value = true
    error.value = null

    try {
      const saved = await createBookmark(bookId.value, JSON.stringify(locator), label())
      bookmarks.value = [saved, ...bookmarks.value]
    } catch (cause) {
      error.value = toIpcError(cause).message
    } finally {
      busy.value = false
    }
  }

  async function remove(bookmark: Bookmark): Promise<void> {
    error.value = null

    try {
      await deleteBookmark(bookId.value, bookmark.id)
      bookmarks.value = bookmarks.value.filter((item) => item.id !== bookmark.id)
    } catch (cause) {
      error.value = toIpcError(cause).message
    }
  }

  async function open(bookmark: Bookmark): Promise<void> {
    const locator = parseReaderLocator(bookmark.locatorJson)

    if (!locator) return

    await applyLocator(locator)
  }

  return { bookmarks, busy, error, load, reset, add, remove, open }
}
