import { ref, type Ref } from 'vue'

import { useContextMenu } from '@/components/ui/useContextMenu'
import type {
  EditorAdapter,
  EditorSelection,
} from '@/features/writer/services/editor/editorAdapter'

const EMPTY_SELECTION: EditorSelection = { from: 0, to: 0, empty: true, text: '' }

export interface WriterEditorMenuOptions {
  /** 用当前选区新建伏笔。 */
  onForeshadow: (selection: EditorSelection) => void
  onNotice: (message: string) => void
  onError: (message: string) => void
}

/**
 * 正文右键菜单：剪切 / 复制 / 粘贴 / 全选 / 伏笔。
 * WebView 默认右键菜单已在 main.ts 关闭，这里提供写作场景需要的动作。
 */
export function useWriterEditorMenu(
  editor: Ref<EditorAdapter | null>,
  options: WriterEditorMenuOptions,
) {
  const menu = useContextMenu()
  const selection = ref<EditorSelection>(EMPTY_SELECTION)

  function openAt(event: MouseEvent) {
    const current = editor.value?.getSelection() ?? EMPTY_SELECTION
    selection.value = current

    menu.openAt(event, [
      { id: 'cut', label: '剪切', shortcut: 'Ctrl+X', disabled: current.empty },
      { id: 'copy', label: '复制', shortcut: 'Ctrl+C', disabled: current.empty },
      { id: 'paste', label: '粘贴', shortcut: 'Ctrl+V' },
      { id: 'select-all', label: '全选', shortcut: 'Ctrl+A', disabled: !editor.value },
      { id: 'foreshadow', label: '伏笔', disabled: current.empty },
    ])
  }

  async function select(id: string) {
    const adapter = editor.value
    menu.close()
    if (!adapter) return

    if (id === 'copy') {
      await copySelection()
      return
    }

    if (id === 'cut') {
      if (await copySelection()) adapter.deleteSelection()
      return
    }

    if (id === 'paste') {
      await pasteClipboard(adapter)
      return
    }

    if (id === 'select-all') {
      adapter.selectAll()
      return
    }

    if (id === 'foreshadow') {
      options.onForeshadow(selection.value)
    }
  }

  async function copySelection(): Promise<boolean> {
    const text = selection.value.text
    if (!text) return false

    if (!navigator.clipboard?.writeText) {
      options.onError('当前环境无法访问剪贴板')
      return false
    }

    try {
      await navigator.clipboard.writeText(text)
      options.onNotice('已复制')
      return true
    } catch {
      options.onError('复制失败')
      return false
    }
  }

  async function pasteClipboard(adapter: EditorAdapter) {
    if (!navigator.clipboard?.readText) {
      options.onError('当前环境无法读取剪贴板，请使用 Ctrl+V')
      return
    }

    try {
      const text = await navigator.clipboard.readText()
      if (text) adapter.insertText(text)
    } catch {
      options.onError('无法读取剪贴板，请使用 Ctrl+V')
    }
  }

  return { menu, openAt, select }
}
