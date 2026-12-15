import { ref } from 'vue'
import { toIpcError } from '@/services/ipc/invoke'
import type { Excerpt } from '@/types/app'
import {
  createExcerpt,
  deleteExcerpt,
  listExcerpts,
  updateExcerptNote,
} from '../services/excerpts'
import { parseReaderLocator } from '../services/readerUtils'
import type { ReaderLocator } from '../services/readerAdapter'

interface ReaderExcerptsOptions {
  bookId: { readonly value: string }
  applyLocator: (locator: ReaderLocator) => Promise<void>
  openExcerptsSidebar: () => void
  clearSelection: () => void
  confirmDelete?: (message: string) => boolean
}

/**
 * 摘录的加载、创建、定位、删除与备注编辑。
 * 选区捕获留在页面，这里接收已生成的文本与 locator。
 */
export function useReaderExcerpts(options: ReaderExcerptsOptions) {
  const { bookId, applyLocator, openExcerptsSidebar, clearSelection, confirmDelete } = options
  const confirm = (message: string) =>
    confirmDelete ? confirmDelete(message) : window.confirm(message)
  const excerpts = ref<Excerpt[]>([])
  const busy = ref(false)
  const error = ref<string | null>(null)
  const editingId = ref<string | null>(null)
  const noteDraft = ref('')

  async function load(): Promise<void> {
    try {
      excerpts.value = await listExcerpts({ bookId: bookId.value })
    } catch {
      excerpts.value = []
    }
  }

  function reset(): void {
    excerpts.value = []
  }

  async function createFromSelection(text: string, locatorJson: string): Promise<Excerpt | null> {
    if (busy.value) return null

    busy.value = true
    error.value = null

    try {
      const saved = await createExcerpt(bookId.value, locatorJson, text)

      excerpts.value = [saved, ...excerpts.value]
      clearSelection()
      openExcerptsSidebar()
      editingId.value = saved.id
      noteDraft.value = ''

      return saved
    } catch (cause) {
      error.value = toIpcError(cause).message
      return null
    } finally {
      busy.value = false
    }
  }

  /** 定位到原文，只跳转不进入备注编辑态。 */
  async function select(excerpt: Excerpt): Promise<void> {
    const locator = excerpt.locatorJson ? parseReaderLocator(excerpt.locatorJson) : null

    if (locator) {
      await applyLocator(locator)
    }

    openExcerptsSidebar()
  }

  function edit(excerpt: Excerpt): void {
    editingId.value = excerpt.id
    noteDraft.value = excerpt.note ?? ''
  }

  function cancelEdit(): void {
    if (busy.value) return
    editingId.value = null
    noteDraft.value = ''
  }

  async function remove(excerpt: Excerpt): Promise<void> {
    if (busy.value) return
    if (!confirm('删除这条摘录？')) return

    busy.value = true
    error.value = null

    try {
      await deleteExcerpt(bookId.value, excerpt.id)
      excerpts.value = excerpts.value.filter((item) => item.id !== excerpt.id)

      if (editingId.value === excerpt.id) {
        editingId.value = null
        noteDraft.value = ''
      }
    } catch (cause) {
      error.value = toIpcError(cause).message
    } finally {
      busy.value = false
    }
  }

  async function saveNote(excerpt: Excerpt): Promise<void> {
    if (busy.value) return

    busy.value = true
    error.value = null

    try {
      const note = noteDraft.value.trim()
      const saved = await updateExcerptNote(bookId.value, excerpt.id, note || null)

      excerpts.value = excerpts.value.map((item) => (item.id === saved.id ? saved : item))
      editingId.value = null
      noteDraft.value = ''
    } catch (cause) {
      error.value = toIpcError(cause).message
    } finally {
      busy.value = false
    }
  }

  return {
    excerpts,
    busy,
    error,
    editingId,
    noteDraft,
    load,
    reset,
    createFromSelection,
    select,
    edit,
    cancelEdit,
    remove,
    saveNote,
  }
}
