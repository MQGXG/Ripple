import { Editor } from '@tiptap/vue-3'
import StarterKit from '@tiptap/starter-kit'
import Placeholder from '@tiptap/extension-placeholder'
import { Markdown } from '@tiptap/markdown'

import type {
  EditorAdapter,
  EditorAdapterOptions,
  TipTapDoc,
} from './editorAdapter'
import { DocumentImage } from './extensions/DocumentImage'

export function createTipTapEditorAdapter(options: EditorAdapterOptions): EditorAdapter {
  let suppressUpdate = false

  const editor = new Editor({
    element: options.element,
    extensions: [
      StarterKit.configure({
        link: { openOnClick: false },
      }),
      DocumentImage,
      Placeholder.configure({
        placeholder: options.placeholder ?? '开始写作…',
      }),
      Markdown,
    ],
    content: options.content,
    editorProps: {
      attributes: {
        class: 'writer-prose focus:outline-none',
      },
    },
    onUpdate: () => {
      if (!suppressUpdate) options.onUpdate?.()
    },
    onSelectionUpdate: () => {
      options.onSelectionChange?.()
    },
  })

  return {
    destroy() {
      editor.destroy()
    },
    getJSON() {
      return editor.getJSON() as TipTapDoc
    },
    getText() {
      return editor.getText({ blockSeparator: '\n' })
    },
    setContent(content: TipTapDoc) {
      suppressUpdate = true
      editor.commands.setContent(content, { emitUpdate: false })
      suppressUpdate = false
    },
    focus() {
      editor.commands.focus()
    },
    isActive(name: string, attrs?: Record<string, unknown>) {
      return editor.isActive(name, attrs)
    },
    canUndo() {
      return editor.can().undo()
    },
    canRedo() {
      return editor.can().redo()
    },
    undo() {
      editor.commands.undo()
    },
    redo() {
      editor.commands.redo()
    },
    toggleBold() {
      editor.chain().focus().toggleBold().run()
    },
    toggleItalic() {
      editor.chain().focus().toggleItalic().run()
    },
    toggleStrike() {
      editor.chain().focus().toggleStrike().run()
    },
    setHeading(level: 1 | 2 | 3) {
      editor.chain().focus().toggleHeading({ level }).run()
    },
    toggleBulletList() {
      editor.chain().focus().toggleBulletList().run()
    },
    toggleOrderedList() {
      editor.chain().focus().toggleOrderedList().run()
    },
    toggleBlockquote() {
      editor.chain().focus().toggleBlockquote().run()
    },
    toggleCodeBlock() {
      editor.chain().focus().toggleCodeBlock().run()
    },
    setLink(url: string) {
      editor.chain().focus().extendMarkRange('link').setLink({ href: url }).run()
    },
    unsetLink() {
      editor.chain().focus().extendMarkRange('link').unsetLink().run()
    },
    setImage(relativePath: string, alt?: string) {
      editor
        .chain()
        .focus()
        .setImage({ src: relativePath, alt: alt ?? '' })
        .run()
    },
    setHorizontalRule() {
      editor.chain().focus().setHorizontalRule().run()
    },
    centerCursor() {
      const view = editor.view
      const scroller = view.dom.closest('.writer-editor') as HTMLElement | null

      if (!scroller) return

      try {
        const coords = view.coordsAtPos(view.state.selection.head)
        const rect = scroller.getBoundingClientRect()
        const target = rect.top + rect.height / 2
        const delta = coords.top - target

        // 1px 以内不滚动，避免输入时抖动。
        if (Math.abs(delta) > 1) {
          scroller.scrollTop += delta
        }
      } catch {
        // 选区在销毁或重排时可能暂时不可见，忽略即可。
      }
    },
  }
}
