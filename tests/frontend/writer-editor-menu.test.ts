import { ref } from 'vue'
import { describe, expect, it, vi } from 'vitest'

import { useWriterEditorMenu } from '@/features/writer/composables/useWriterEditorMenu'
import type {
  EditorAdapter,
  EditorSelection,
} from '@/features/writer/services/editor/editorAdapter'

function createEditor(selection: EditorSelection) {
  const getSelection = vi.fn(() => selection)
  const deleteSelection = vi.fn(() => true)
  const insertText = vi.fn()
  const selectAll = vi.fn()

  return {
    editor: ref({
      getSelection,
      deleteSelection,
      insertText,
      selectAll,
    } as unknown as EditorAdapter),
    getSelection,
    deleteSelection,
    insertText,
    selectAll,
  }
}

function contextMenuEvent() {
  return new MouseEvent('contextmenu', { clientX: 20, clientY: 30 })
}

describe('useWriterEditorMenu 正文右键菜单', () => {
  it('右键菜单包含剪切 / 复制 / 粘贴 / 全选 / 伏笔，空选区禁用剪贴动作', () => {
    const { editor } = createEditor({ from: 3, to: 3, empty: true, text: '' })
    const menu = useWriterEditorMenu(editor, {
      onForeshadow: vi.fn(),
      onNotice: vi.fn(),
      onError: vi.fn(),
    })

    menu.openAt(contextMenuEvent())

    const items = menu.menu.items.value
    expect(items.map((item) => item.label)).toEqual(['剪切', '复制', '粘贴', '全选', '伏笔'])
    expect(items.find((item) => item.id === 'cut')?.disabled).toBe(true)
    expect(items.find((item) => item.id === 'copy')?.disabled).toBe(true)
    expect(items.find((item) => item.id === 'foreshadow')?.disabled).toBeUndefined()
  })

  it('选中文字后点「伏笔」传出当前选区', async () => {
    const selection = { from: 5, to: 8, empty: false, text: '旧钥匙' }
    const { editor } = createEditor(selection)
    const onForeshadow = vi.fn()
    const menu = useWriterEditorMenu(editor, {
      onForeshadow,
      onNotice: vi.fn(),
      onError: vi.fn(),
    })

    menu.openAt(contextMenuEvent())
    await menu.select('foreshadow')

    expect(onForeshadow).toHaveBeenCalledWith(selection)
    expect(menu.menu.open.value).toBe(false)
  })

  it('「全选」直接调用编辑器适配器', async () => {
    const { editor, selectAll } = createEditor({ from: 3, to: 3, empty: true, text: '' })
    const menu = useWriterEditorMenu(editor, {
      onForeshadow: vi.fn(),
      onNotice: vi.fn(),
      onError: vi.fn(),
    })

    await menu.select('select-all')

    expect(selectAll).toHaveBeenCalledTimes(1)
  })
})
