import { Editor } from '@tiptap/vue-3'
import StarterKit from '@tiptap/starter-kit'
import Placeholder from '@tiptap/extension-placeholder'
import { Markdown } from '@tiptap/markdown'
import type { Node as ProseMirrorNode } from '@tiptap/pm/model'
import { Plugin, PluginKey } from '@tiptap/pm/state'
import { Decoration, DecorationSet } from '@tiptap/pm/view'

import type { EditorAdapter, EditorAdapterOptions, TipTapDoc } from './editorAdapter'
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

  const findHighlightKey = new PluginKey<DecorationSet>('findHighlight')
  const findHighlightPlugin = new Plugin<DecorationSet>({
    key: findHighlightKey,
    state: {
      init: () => DecorationSet.empty,
      apply(transaction, decorations) {
        const meta = transaction.getMeta(findHighlightKey) as DecorationSet | undefined

        return meta === undefined ? decorations.map(transaction.mapping, transaction.doc) : meta
      },
    },
    props: {
      decorations(state) {
        return findHighlightKey.getState(state)
      },
    },
  })
  editor.registerPlugin(findHighlightPlugin)

  function buildFindDecorations(query: string): DecorationSet {
    if (!query) return DecorationSet.empty

    const decorations: Decoration[] = []

    editor.state.doc.descendants((node, pos) => {
      if (!node.isText) return

      const text = node.text ?? ''
      let index = text.indexOf(query)

      while (index >= 0) {
        decorations.push(
          Decoration.inline(pos + index, pos + index + query.length, {
            class: 'find-match',
          }),
        )
        index = text.indexOf(query, index + query.length)
      }
    })

    return DecorationSet.create(editor.state.doc, decorations)
  }

  function collectMatches(query: string): Array<{ from: number; to: number }> {
    const matches: Array<{ from: number; to: number }> = []
    if (!query) return matches

    editor.state.doc.descendants((node, pos) => {
      if (!node.isText) return

      const text = node.text ?? ''
      let index = text.indexOf(query)

      while (index >= 0) {
        matches.push({ from: pos + index, to: pos + index + query.length })
        index = text.indexOf(query, index + query.length)
      }
    })

    return matches
  }

  function isEmptyParagraph(node: ProseMirrorNode): boolean {
    if (node.type.name !== 'paragraph') return false
    if (node.textContent.trim() !== '') return false

    let hasNonText = false
    node.descendants((child) => {
      if (!child.isText) hasNonText = true
    })

    return !hasNonText
  }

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
    findText(query, direction = 'next') {
      const matches = collectMatches(query)
      if (matches.length === 0) return false

      const selection = editor.state.selection
      const target =
        direction === 'prev'
          ? ([...matches].reverse().find((match) => match.to <= selection.from) ??
            matches[matches.length - 1])
          : (matches.find((match) => match.from >= selection.to) ?? matches[0])

      editor
        .chain()
        .focus()
        .setTextSelection({ from: target.from, to: target.to })
        .scrollIntoView()
        .run()
      return true
    },
    replaceText(query, replacement) {
      const matches = collectMatches(query)
      if (matches.length === 0) return false

      const selection = editor.state.selection
      const selected = editor.state.doc.textBetween(selection.from, selection.to, '\n', '\n')
      const target =
        selected === query
          ? { from: selection.from, to: selection.to }
          : (matches.find((match) => match.from >= selection.from) ?? matches[0])

      editor.view.dispatch(editor.state.tr.insertText(replacement, target.from, target.to))
      return true
    },
    replaceAll(query, replacement) {
      const matches = collectMatches(query)
      if (matches.length === 0) return 0

      const tr = editor.state.tr
      for (const match of [...matches].reverse()) {
        tr.insertText(replacement, match.from, match.to)
      }
      editor.view.dispatch(tr)
      return matches.length
    },
    countMatches(query) {
      return collectMatches(query).length
    },
    highlightMatches(query) {
      const decorations = buildFindDecorations(query)
      editor.view.dispatch(editor.state.tr.setMeta(findHighlightKey, decorations))
      return decorations.find().length
    },
    clearMatchHighlights() {
      editor.view.dispatch(editor.state.tr.setMeta(findHighlightKey, DecorationSet.empty))
    },
    tidyParagraphs() {
      const doc = editor.state.doc
      let totalEmpty = 0

      doc.forEach((node) => {
        if (isEmptyParagraph(node)) totalEmpty += 1
      })

      const keepFirstEmpty = doc.childCount > 0 && totalEmpty === doc.childCount
      const ranges: Array<{ from: number; to: number }> = []
      let previousEmpty = false
      let sawFirstEmpty = false

      doc.forEach((node, offset) => {
        if (!isEmptyParagraph(node)) {
          previousEmpty = false
          return
        }

        if (keepFirstEmpty && !sawFirstEmpty) {
          sawFirstEmpty = true
          previousEmpty = true
          return
        }

        const isLast = offset + node.nodeSize >= doc.content.size
        const shouldRemove = offset === 0 || previousEmpty || isLast

        if (shouldRemove) {
          ranges.push({ from: offset, to: offset + node.nodeSize })
        } else {
          previousEmpty = true
        }
      })

      if (ranges.length === 0) return 0

      const tr = editor.state.tr
      for (let index = ranges.length - 1; index >= 0; index -= 1) {
        tr.delete(ranges[index].from, ranges[index].to)
      }

      editor.view.dispatch(tr)
      return ranges.length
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
