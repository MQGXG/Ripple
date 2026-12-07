import { ref } from 'vue'
import { toIpcError } from '@/services/ipc/invoke'
import type { ContentColorSettings, TermHighlight } from '@/types/app'
import {
  createTermHighlight,
  defaultContentColorSettings,
  deleteTermHighlight,
  exportTermHighlights,
  getContentColorSettings,
  importTermHighlights,
  listTermHighlights,
  saveContentColorSettings,
  updateTermHighlight,
} from '../services/termHighlights'

interface ReaderTermHighlightsOptions {
  bookId: { readonly value: string }
  applyColoring: () => void
  confirmAction?: (message: string) => boolean
}

/**
 * 术语高亮的加载、分组增删改、合并拆分、导入导出与内容上色开关。
 * DOM 定位与引擎着色仍由页面负责，通过 applyColoring 回调触发。
 */
export function useReaderTermHighlights(options: ReaderTermHighlightsOptions) {
  const { bookId, applyColoring, confirmAction } = options
  const groups = ref<TermHighlight[]>([])
  const panelOpen = ref(false)
  const initialTerms = ref('')
  const editOpen = ref(false)
  const editGroup = ref<TermHighlight | null>(null)
  const editInitialTerms = ref('')
  const busy = ref(false)
  const error = ref<string | null>(null)
  const notice = ref<string | null>(null)
  const contentColorSettings = ref<ContentColorSettings>({ ...defaultContentColorSettings })

  function confirm(message: string): boolean {
    return confirmAction ? confirmAction(message) : window.confirm(message)
  }

  async function load(): Promise<void> {
    try {
      groups.value = await listTermHighlights(bookId.value)
    } catch {
      groups.value = []
    }

    applyColoring()
  }

  async function loadSettings(): Promise<void> {
    try {
      contentColorSettings.value = await getContentColorSettings()
    } catch {
      contentColorSettings.value = { ...defaultContentColorSettings }
    }

    applyColoring()
  }

  async function reload(): Promise<void> {
    groups.value = await listTermHighlights(bookId.value)
    applyColoring()
  }

  function openPanel(): void {
    initialTerms.value = ''
    panelOpen.value = true
  }

  function openFromSelection(text: string): void {
    editGroup.value = null
    editInitialTerms.value = text.slice(0, 50)
    editOpen.value = true
  }

  function openCreate(): void {
    error.value = null
    editGroup.value = null
    editInitialTerms.value = ''
    editOpen.value = true
  }

  function openEdit(group: TermHighlight): void {
    error.value = null
    editGroup.value = group
    editInitialTerms.value = ''
    editOpen.value = true
  }

  async function remove(group: TermHighlight): Promise<void> {
    if (busy.value) return

    if (!confirm(`删除高亮词「${group.terms.join('、')}」？`)) return

    busy.value = true
    error.value = null

    try {
      await deleteTermHighlight(group.id)
      await reload()
    } catch (cause) {
      error.value = toIpcError(cause).message
    } finally {
      busy.value = false
    }
  }

  async function merge(): Promise<void> {
    if (busy.value) return

    const buckets = new Map<string, TermHighlight[]>()

    for (const group of groups.value) {
      const key = `${group.color}|${group.bookId ?? 'global'}`
      const bucket = buckets.get(key) ?? []
      bucket.push(group)
      buckets.set(key, bucket)
    }

    const merges = [...buckets.values()].filter((bucket) => bucket.length > 1)

    if (merges.length === 0) {
      error.value = '没有同色同作用域的高亮词需要合并。'
      return
    }

    if (!confirm(`将 ${merges.length} 组同色高亮词合并？`)) return

    busy.value = true
    error.value = null

    try {
      for (const bucket of merges) {
        const [first, ...rest] = bucket
        if (!first) continue
        const terms: string[] = []

        for (const group of bucket) {
          for (const term of group.terms) {
            if (!terms.some((existing) => existing.toLowerCase() === term.toLowerCase())) {
              terms.push(term)
            }
          }
        }

        await updateTermHighlight(first.id, {
          bookId: first.bookId,
          color: first.color,
          terms,
        })

        for (const group of rest) {
          await deleteTermHighlight(group.id)
        }
      }

      await reload()
    } catch (cause) {
      error.value = toIpcError(cause).message
    } finally {
      busy.value = false
    }
  }

  async function split(group: TermHighlight): Promise<void> {
    if (busy.value) return

    if (!confirm(`把「${group.terms.join('、')}」按词拆分为独立分组？`)) return

    busy.value = true
    error.value = null

    try {
      for (const term of group.terms) {
        await createTermHighlight({
          bookId: group.bookId,
          color: group.color,
          terms: [term],
        })
      }

      await deleteTermHighlight(group.id)
      await reload()
    } catch (cause) {
      error.value = toIpcError(cause).message
    } finally {
      busy.value = false
    }
  }

  async function exportFile(): Promise<void> {
    if (busy.value) return

    busy.value = true
    error.value = null
    notice.value = null

    try {
      const result = await exportTermHighlights()

      if (result) {
        notice.value = `已导出 ${result.count} 组高亮词。`
      }
    } catch (cause) {
      error.value = toIpcError(cause).message
    } finally {
      busy.value = false
    }
  }

  async function importFile(): Promise<void> {
    if (busy.value) return

    busy.value = true
    error.value = null
    notice.value = null

    try {
      const imported = await importTermHighlights()

      if (imported !== null) {
        await reload()
        notice.value = `已导入 ${imported} 组高亮词。`
      }
    } catch (cause) {
      error.value = toIpcError(cause).message
    } finally {
      busy.value = false
    }
  }

  async function onSaved(): Promise<void> {
    error.value = null

    try {
      await reload()
    } catch (cause) {
      error.value = toIpcError(cause).message
    }
  }

  function onGroupsChanged(next: TermHighlight[]): void {
    groups.value = next
    applyColoring()
  }

  function onSettingsChanged(settings: ContentColorSettings): void {
    contentColorSettings.value = settings
    applyColoring()
  }

  async function toggleColoring(): Promise<void> {
    const next = {
      ...contentColorSettings.value,
      enabled: !contentColorSettings.value.enabled,
    }

    contentColorSettings.value = next
    applyColoring()

    try {
      contentColorSettings.value = await saveContentColorSettings(next)
      applyColoring()
    } catch {
      // 设置保存失败时保留本次会话内的开关状态。
    }
  }

  return {
    groups,
    panelOpen,
    initialTerms,
    editOpen,
    editGroup,
    editInitialTerms,
    busy,
    error,
    notice,
    contentColorSettings,
    load,
    loadSettings,
    reload,
    openPanel,
    openFromSelection,
    openCreate,
    openEdit,
    remove,
    merge,
    split,
    exportFile,
    importFile,
    onSaved,
    onGroupsChanged,
    onSettingsChanged,
    toggleColoring,
  }
}
