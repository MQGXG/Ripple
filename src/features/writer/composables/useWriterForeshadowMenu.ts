import { type Ref } from 'vue'

import { useWriterEditorMenu } from '@/features/writer/composables/useWriterEditorMenu'
import type {
  EditorAdapter,
  EditorSelection,
} from '@/features/writer/services/editor/editorAdapter'
import type { ForeshadowLocator } from '@/types/app'

export interface WriterForeshadowMenuOptions {
  /** 当前打开的章节；未打开时返回 null。 */
  activeDocument: () => { id: string; title: string } | null
  /** 编辑器内尚未提交的标题，优先于文档标题。 */
  currentTitle: () => string
  onForeshadow: (locator: ForeshadowLocator) => void
  onNotice: (message: string) => void
  onError: (message: string) => void
}

/**
 * 正文右键菜单与伏笔位置锚点的桥接：
 * 菜单负责剪切 / 复制 / 粘贴 / 全选 / 伏笔，这里把选区转换成伏笔位置。
 */
export function useWriterForeshadowMenu(
  editor: Ref<EditorAdapter | null>,
  options: WriterForeshadowMenuOptions,
) {
  const editorMenu = useWriterEditorMenu(editor, {
    onForeshadow: (selection) => {
      const locator = locatorFromSelection(selection)
      if (locator) options.onForeshadow(locator)
    },
    onNotice: options.onNotice,
    onError: options.onError,
  })

  function locatorFromSelection(selection: EditorSelection): ForeshadowLocator | null {
    const document = options.activeDocument()
    if (!document || selection.empty || !selection.text.trim()) return null

    return {
      documentId: document.id,
      documentTitle: options.currentTitle().trim() || document.title,
      from: selection.from,
      to: selection.to,
      text: selection.text,
    }
  }

  /** 读取编辑器当前选区；面板与弹窗的「使用当前选区」共用。 */
  function captureLocator(): ForeshadowLocator | null {
    const selection = editor.value?.getSelection()
    return selection ? locatorFromSelection(selection) : null
  }

  return {
    menu: editorMenu.menu,
    openAt: editorMenu.openAt,
    select: editorMenu.select,
    captureLocator,
  }
}
