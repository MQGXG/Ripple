import { reactive, ref } from 'vue'
import { toIpcError } from '@/services/ipc/invoke'
import type { ReaderNote } from '@/types/app'
import {
  createReaderNote,
  deleteReaderNote,
  listReaderNotes,
  updateReaderNote,
} from '../services/readerNotes'
import { parseReaderLocator } from '../services/readerUtils'
import type { ReaderLocator, ReaderSelection } from '../services/readerAdapter'

interface ReaderNotesOptions {
  bookId: { readonly value: string }
  applyLocator: (locator: ReaderLocator) => Promise<void>
  openNotesSidebar: () => void
  confirmDelete?: (message: string) => boolean
}

/**
 * 阅读笔记的加载、编辑草稿、编辑器浮层与增删改。
 * 选区定位仍在页面捕获，这里只接收已生成的 locator。
 */
export function useReaderNotes(options: ReaderNotesOptions) {
  const { bookId, applyLocator, openNotesSidebar, confirmDelete } = options
  const notes = ref<ReaderNote[]>([])
  const busy = ref(false)
  const error = ref<string | null>(null)
  const editingId = ref<string | null>(null)
  const draft = ref('')
  const lastCreatedId = ref<string | null>(null)
  const composer = reactive({
    open: false,
    editingId: null as string | null,
    quote: '',
    content: '',
    locatorJson: '',
    rect: undefined as ReaderSelection['rect'],
  })

  function confirm(message: string): boolean {
    return confirmDelete ? confirmDelete(message) : window.confirm(message)
  }

  async function load(): Promise<void> {
    try {
      notes.value = await listReaderNotes(bookId.value)
    } catch {
      notes.value = []
    }
  }

  function reset(): void {
    notes.value = []
    lastCreatedId.value = null
  }

  async function saveComposer(content: string): Promise<void> {
    if (busy.value) return

    busy.value = true
    error.value = null

    try {
      if (composer.editingId) {
        const updated = await updateReaderNote(composer.editingId, content)
        notes.value = notes.value.map((note) => (note.id === updated.id ? updated : note))
      } else {
        const created = await createReaderNote({
          bookId: bookId.value,
          locatorJson: composer.locatorJson,
          quote: composer.quote,
          content,
        })
        notes.value = [...notes.value, created]
        lastCreatedId.value = created.id
        openNotesSidebar()
      }

      composer.open = false
    } catch (cause) {
      error.value = toIpcError(cause).message
    } finally {
      busy.value = false
    }
  }

  async function select(note: ReaderNote): Promise<void> {
    const locator = parseReaderLocator(note.locatorJson)

    if (locator) {
      await applyLocator(locator)
    }
  }

  function edit(note: ReaderNote): void {
    editingId.value = note.id
    draft.value = note.content
  }

  function cancelEdit(): void {
    if (busy.value) return
    editingId.value = null
    draft.value = ''
  }

  async function save(note: ReaderNote): Promise<void> {
    if (busy.value) return

    busy.value = true
    error.value = null

    try {
      const updated = await updateReaderNote(note.id, draft.value)
      notes.value = notes.value.map((item) => (item.id === updated.id ? updated : item))
      editingId.value = null
      draft.value = ''
    } catch (cause) {
      error.value = toIpcError(cause).message
    } finally {
      busy.value = false
    }
  }

  async function remove(note: ReaderNote): Promise<void> {
    if (busy.value) return

    if (!confirm('删除这条阅读笔记？')) return

    busy.value = true
    error.value = null

    try {
      await deleteReaderNote(note.id)
      notes.value = notes.value.filter((item) => item.id !== note.id)

      if (editingId.value === note.id) {
        editingId.value = null
        draft.value = ''
      }
    } catch (cause) {
      error.value = toIpcError(cause).message
    } finally {
      busy.value = false
    }
  }

  return {
    notes,
    busy,
    error,
    editingId,
    draft,
    composer,
    load,
    reset,
    saveComposer,
    select,
    edit,
    cancelEdit,
    save,
    remove,
    lastCreatedId,
  }
}
