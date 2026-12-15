import { ref } from 'vue'
import { toIpcError } from '@/services/ipc/invoke'
import type { Highlight, HighlightAnnotation } from '@/types/app'
import {
  createAnnotation,
  createHighlight,
  deleteAnnotation,
  deleteHighlight,
  listHighlights,
  updateAnnotation,
  updateHighlightColor,
} from '../services/annotations'
import { parseReaderLocator } from '../services/readerUtils'
import type { ReaderLocator, ReaderSelection } from '../services/readerAdapter'

interface ReaderAnnotationsOptions {
  bookId: { readonly value: string }
  mode: { readonly value: 'epub' | 'text' | 'pdf' | null }
  getSelection: () => ReaderSelection | null
  selectionLocator: (selection: ReaderSelection) => ReaderLocator | null
  applyLocator: (locator: ReaderLocator) => Promise<void>
  clearSelection: () => void
  addEpubHighlight: (cfi: string, fill: string, onClick: () => void) => void
  removeEpubHighlight: (cfi: string) => void
  highlightFill: (color: string | null) => string
  openHighlightsSidebar: () => void
  confirmDelete?: (message: string) => boolean
}

/**
 * 高亮与批注：加载、EPUB 渲染、创建、改色、删除与批注增删。
 * 选区捕获与适配器细节通过回调注入，保持页面职责不变。
 */
export function useReaderAnnotations(options: ReaderAnnotationsOptions) {
  const {
    bookId,
    mode,
    getSelection,
    selectionLocator,
    applyLocator,
    clearSelection,
    addEpubHighlight,
    removeEpubHighlight,
    highlightFill,
    openHighlightsSidebar,
    confirmDelete,
  } = options
  const confirm = (message: string) =>
    confirmDelete ? confirmDelete(message) : window.confirm(message)

  const highlights = ref<Highlight[]>([])
  const busy = ref(false)
  const error = ref<string | null>(null)
  const editingId = ref<string | null>(null)
  const annotationDraft = ref('')

  function cfiOf(highlight: Highlight): string | null {
    const locator = parseReaderLocator(highlight.locatorJson)
    return locator?.type === 'epub' ? locator.cfi : null
  }

  function clearRendered(): void {
    for (const highlight of highlights.value) {
      const cfi = cfiOf(highlight)

      if (cfi) {
        removeEpubHighlight(cfi)
      }
    }
  }

  function render(): void {
    if (mode.value !== 'epub') return

    clearRendered()

    for (const highlight of highlights.value) {
      const cfi = cfiOf(highlight)

      if (cfi) {
        addEpubHighlight(cfi, highlightFill(highlight.color), () => openById(highlight.id))
      }
    }
  }

  async function load(): Promise<void> {
    try {
      highlights.value = await listHighlights(bookId.value)
      render()
    } catch {
      highlights.value = []
    }
  }

  function reset(): void {
    highlights.value = []
  }

  function edit(highlight: Highlight): void {
    editingId.value = highlight.id
    annotationDraft.value = highlight.annotations[0]?.content ?? ''
  }

  function cancelEdit(): void {
    if (busy.value) return
    editingId.value = null
    annotationDraft.value = ''
  }

  function openById(id: string): void {
    const highlight = highlights.value.find((item) => item.id === id)

    if (!highlight) return

    openHighlightsSidebar()
    edit(highlight)
  }

  /** 定位到原文，只跳转不自动进入批注编辑态。 */
  async function select(highlight: Highlight): Promise<void> {
    const locator = parseReaderLocator(highlight.locatorJson)

    if (locator) {
      await applyLocator(locator)
    }

    openHighlightsSidebar()
  }

  async function add(color: string): Promise<Highlight | null> {
    const selected = getSelection()

    if (!selected || busy.value) return null

    busy.value = true
    error.value = null

    try {
      const locator = selectionLocator(selected)

      if (!locator) return null

      const saved = await createHighlight(
        bookId.value,
        JSON.stringify(locator),
        selected.text,
        color,
      )

      highlights.value = [...highlights.value, saved]

      if (locator.type === 'epub') {
        addEpubHighlight(locator.cfi, highlightFill(color), () => openById(saved.id))
      }

      clearSelection()

      return saved
    } catch (cause) {
      error.value = toIpcError(cause).message
      return null
    } finally {
      busy.value = false
    }
  }

  async function changeColor(highlight: Highlight, color: string): Promise<void> {
    if (busy.value) return

    busy.value = true
    error.value = null

    try {
      const saved = await updateHighlightColor(bookId.value, highlight.id, color)

      highlights.value = highlights.value.map((item) =>
        item.id === saved.id ? { ...item, color: saved.color } : item,
      )

      const cfi = cfiOf(highlight)

      if (cfi) {
        removeEpubHighlight(cfi)
        addEpubHighlight(cfi, highlightFill(color), () => openById(highlight.id))
      }
    } catch (cause) {
      error.value = toIpcError(cause).message
    } finally {
      busy.value = false
    }
  }

  async function remove(highlight: Highlight): Promise<void> {
    if (busy.value) return
    if (!confirm('删除这条标注？')) return

    busy.value = true
    error.value = null

    try {
      await deleteHighlight(bookId.value, highlight.id)

      const cfi = cfiOf(highlight)

      if (cfi) {
        removeEpubHighlight(cfi)
      }

      highlights.value = highlights.value.filter((item) => item.id !== highlight.id)

      if (editingId.value === highlight.id) {
        editingId.value = null
        annotationDraft.value = ''
      }
    } catch (cause) {
      error.value = toIpcError(cause).message
    } finally {
      busy.value = false
    }
  }

  async function saveAnnotation(highlight: Highlight): Promise<void> {
    const content = annotationDraft.value.trim()

    if (!content || busy.value) return

    busy.value = true
    error.value = null

    try {
      const existing = highlight.annotations[0]
      const saved = existing
        ? await updateAnnotation(bookId.value, existing.id, content)
        : await createAnnotation(bookId.value, highlight.id, content)

      highlights.value = highlights.value.map((item) =>
        item.id !== highlight.id
          ? item
          : {
              ...item,
              annotations: existing
                ? item.annotations.map((annotation) =>
                    annotation.id === saved.id ? saved : annotation,
                  )
                : [...item.annotations, saved],
            },
      )

      // 保存成功后收起当前位置的内联编辑器，避免批注框常驻展开。
      if (editingId.value === highlight.id) {
        editingId.value = null
        annotationDraft.value = ''
      }
    } catch (cause) {
      error.value = toIpcError(cause).message
    } finally {
      busy.value = false
    }
  }

  async function removeAnnotation(
    highlight: Highlight,
    annotation: HighlightAnnotation,
  ): Promise<void> {
    error.value = null

    try {
      await deleteAnnotation(bookId.value, annotation.id)
      highlights.value = highlights.value.map((item) =>
        item.id === highlight.id
          ? {
              ...item,
              annotations: item.annotations.filter((entry) => entry.id !== annotation.id),
            }
          : item,
      )

      if (editingId.value === highlight.id) {
        annotationDraft.value = ''
      }
    } catch (cause) {
      error.value = toIpcError(cause).message
    }
  }

  return {
    highlights,
    busy,
    error,
    editingId,
    annotationDraft,
    load,
    reset,
    render,
    openById,
    edit,
    cancelEdit,
    select,
    add,
    changeColor,
    remove,
    saveAnnotation,
    removeAnnotation,
  }
}
