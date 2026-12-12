import { Editor } from '@tiptap/vue-3'
import StarterKit from '@tiptap/starter-kit'
import Placeholder from '@tiptap/extension-placeholder'
import { TableKit } from '@tiptap/extension-table'
import { Markdown } from '@tiptap/markdown'
import type { Node as ProseMirrorNode } from '@tiptap/pm/model'
import { Plugin, PluginKey, type Transaction } from '@tiptap/pm/state'
import { Decoration, DecorationSet } from '@tiptap/pm/view'

import { createSensitiveMatcher } from '@/features/writer/services/sensitiveMatcher'
import {
  defaultWriterCharacterColor,
  defaultWriterSensitiveColor,
  normalizeWriterColor,
  writerRgba,
} from '@/theme/writerColors'
import type {
  CharacterHighlightEntry,
  EditorAdapter,
  EditorAdapterOptions,
  SensitiveHighlightWord,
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
      TableKit.configure({
        table: { resizable: false },
      }),
      DocumentImage.configure({ resizable: true }),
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
    onUpdate: ({ transaction }) => {
      if (suppressUpdate) return

      options.onUpdate?.()
      emitTyping(transaction)
    },
    onSelectionUpdate: () => {
      options.onSelectionChange?.()
    },
  })

  function emitTyping(transaction: Transaction): void {
    if (!options.onTyping || !transaction.docChanged) return
    // 中文输入法在拼音阶段也会产生 docChanged 事务；必须在这里反馈。
    // compositionend 不一定再派发新事务，若跳过 composing，整段中文输入都不会触发。
    const composing = editor.view.composing

    const inserted: string[] = []

    for (const step of transaction.steps) {
      const slice = (
        step as {
          slice?: {
            content: {
              size: number
              textBetween: (
                from: number,
                to: number,
                blockSeparator?: string,
                leafText?: string,
              ) => string
            }
          }
        }
      ).slice

      if (!slice) continue
      const text = slice.content.textBetween(0, slice.content.size, '\n', '\n')
      if (text) inserted.push(text)
    }

    const text = inserted.join('')
    const grew = transaction.doc.content.size > transaction.before.content.size
    if (!text && !grew && !composing) return

    const uiEvent = transaction.getMeta('uiEvent')
    const source: 'insert' | 'paste' | 'drop' =
      uiEvent === 'paste' ? 'paste' : uiEvent === 'drop' ? 'drop' : 'insert'

    let clientX = window.innerWidth / 2
    let clientY = window.innerHeight / 2

    try {
      const coords = editor.view.coordsAtPos(editor.state.selection.from)
      clientX = (coords.left + coords.right) / 2
      clientY = coords.bottom
    } catch {
      // 光标坐标读取失败时仍保留音效，特效回退到窗口中心。
    }

    options.onTyping({
      text: Array.from(text).slice(-6).join(''),
      clientX,
      clientY,
      source,
    })
  }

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

  const sensitiveHighlightKey = new PluginKey<DecorationSet>('sensitiveHighlight')
  const sensitiveHighlightPlugin = new Plugin<DecorationSet>({
    key: sensitiveHighlightKey,
    state: {
      init: () => DecorationSet.empty,
      apply(transaction, decorations) {
        const meta = transaction.getMeta(sensitiveHighlightKey) as DecorationSet | undefined

        return meta === undefined ? decorations.map(transaction.mapping, transaction.doc) : meta
      },
    },
    props: {
      decorations(state) {
        return sensitiveHighlightKey.getState(state)
      },
    },
  })
  editor.registerPlugin(sensitiveHighlightPlugin)

  const characterHighlightKey = new PluginKey<DecorationSet>('characterHighlight')
  const characterHighlightPlugin = new Plugin<DecorationSet>({
    key: characterHighlightKey,
    state: {
      init: () => DecorationSet.empty,
      apply(transaction, decorations) {
        const meta = transaction.getMeta(characterHighlightKey) as DecorationSet | undefined

        return meta === undefined ? decorations.map(transaction.mapping, transaction.doc) : meta
      },
    },
    props: {
      decorations(state) {
        return characterHighlightKey.getState(state)
      },
    },
  })
  editor.registerPlugin(characterHighlightPlugin)

  let sensitiveMatcherCache: {
    key: string
    matcher: ReturnType<typeof createSensitiveMatcher>
  } | null = null

  let characterMatcherCache: {
    key: string
    matcher: ReturnType<typeof createSensitiveMatcher>
    colors: Map<string, { color: string; name: string }>
  } | null = null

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
    getSelection() {
      const { from, to, empty } = editor.state.selection

      return {
        from,
        to,
        empty,
        text: empty ? '' : editor.state.doc.textBetween(from, to, '\n', '\n'),
      }
    },
    deleteSelection() {
      if (editor.state.selection.empty) return false

      editor.view.dispatch(editor.state.tr.deleteSelection().scrollIntoView())
      return true
    },
    insertText(text) {
      if (!text) return

      const { from, to } = editor.state.selection
      editor.view.dispatch(editor.state.tr.insertText(text, from, to).scrollIntoView())
      editor.commands.focus()
    },
    selectAll() {
      editor.chain().focus().selectAll().run()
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
    setSensitiveHighlights(words: SensitiveHighlightWord[], highlightColor: string) {
      if (words.length === 0) {
        editor.view.dispatch(editor.state.tr.setMeta(sensitiveHighlightKey, DecorationSet.empty))
        return 0
      }

      const color = normalizeWriterColor(highlightColor, defaultWriterSensitiveColor)
      editor.view.dom.style.setProperty('--sensitive-highlight', writerRgba(color, 0.28))

      const cacheKey = words.map((item) => item.word).join('\u0001')

      if (!sensitiveMatcherCache || sensitiveMatcherCache.key !== cacheKey) {
        sensitiveMatcherCache = { key: cacheKey, matcher: createSensitiveMatcher(words) }
      }

      const matcher = sensitiveMatcherCache.matcher
      const decorations: Decoration[] = []

      editor.state.doc.descendants((node, pos) => {
        if (!node.isText) return

        for (const match of matcher.find(node.text ?? '')) {
          decorations.push(
            Decoration.inline(pos + match.from, pos + match.to, {
              class: 'sensitive-match',
              title: `${match.label}：${match.word}`,
            }),
          )
        }
      })

      const set = DecorationSet.create(editor.state.doc, decorations)
      editor.view.dispatch(editor.state.tr.setMeta(sensitiveHighlightKey, set))
      return decorations.length
    },
    clearSensitiveHighlights() {
      editor.view.dispatch(editor.state.tr.setMeta(sensitiveHighlightKey, DecorationSet.empty))
    },
    setCharacterHighlights(entries: CharacterHighlightEntry[]) {
      const matcherEntries: Array<{ word: string; label: string }> = []
      const colors = new Map<string, { color: string; name: string }>()

      for (const entry of entries) {
        const color = normalizeWriterColor(entry.color, defaultWriterCharacterColor)
        colors.set(entry.characterId, {
          color: writerRgba(color, 0.24),
          name: entry.name,
        })

        for (const word of entry.words) {
          const trimmed = word.trim()
          if (trimmed.length > 0) {
            matcherEntries.push({ word: trimmed, label: entry.characterId })
          }
        }
      }

      if (matcherEntries.length === 0) {
        editor.view.dispatch(
          editor.state.tr.setMeta(characterHighlightKey, DecorationSet.empty),
        )
        return 0
      }

      const cacheKey = entries
        .map((entry) => `${entry.characterId}\u0002${entry.color}\u0002${entry.words.join('\u0001')}`)
        .join('\u0003')

      if (!characterMatcherCache || characterMatcherCache.key !== cacheKey) {
        characterMatcherCache = {
          key: cacheKey,
          matcher: createSensitiveMatcher(matcherEntries),
          colors,
        }
      }

      const matcher = characterMatcherCache.matcher
      const decorations: Decoration[] = []

      editor.state.doc.descendants((node, pos) => {
        if (!node.isText) return

        for (const match of matcher.find(node.text ?? '')) {
          const meta = characterMatcherCache?.colors.get(match.label)
          if (!meta) continue

          decorations.push(
            Decoration.inline(pos + match.from, pos + match.to, {
              class: 'character-match',
              style: `--character-highlight: ${meta.color}`,
              title: `角色：${meta.name}`,
            }),
          )
        }
      })

      const set = DecorationSet.create(editor.state.doc, decorations)
      editor.view.dispatch(editor.state.tr.setMeta(characterHighlightKey, set))
      return decorations.length
    },
    clearCharacterHighlights() {
      characterMatcherCache = null
      editor.view.dispatch(editor.state.tr.setMeta(characterHighlightKey, DecorationSet.empty))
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
    toggleUnderline() {
      editor.chain().focus().toggleUnderline().run()
    },
    toggleStrike() {
      editor.chain().focus().toggleStrike().run()
    },
    toggleCode() {
      editor.chain().focus().toggleCode().run()
    },
    setHeading(level: 1 | 2 | 3) {
      editor.chain().focus().toggleHeading({ level }).run()
    },
    setParagraph() {
      editor.chain().focus().setParagraph().run()
    },
    clearFormat() {
      editor.chain().focus().unsetAllMarks().clearNodes().run()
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
    insertTable(rows: number, cols: number) {
      editor.chain().focus().insertTable({ rows, cols, withHeaderRow: true }).run()
    },
    addTableRow() {
      editor.chain().focus().addRowAfter().run()
    },
    deleteTableRow() {
      editor.chain().focus().deleteRow().run()
    },
    addTableColumn() {
      editor.chain().focus().addColumnAfter().run()
    },
    deleteTableColumn() {
      editor.chain().focus().deleteColumn().run()
    },
    deleteTable() {
      editor.chain().focus().deleteTable().run()
    },
    getLinkHref() {
      const href = editor.getAttributes('link').href as unknown
      return typeof href === 'string' && href.length > 0 ? href : null
    },
    setLink(url: string) {
      const { empty } = editor.state.selection

      // 空选区且不在链接内时直接插入带链接的地址文本，否则只改选区或当前链接。
      if (empty && !editor.isActive('link')) {
        editor
          .chain()
          .focus()
          .insertContent({
            type: 'text',
            text: url,
            marks: [{ type: 'link', attrs: { href: url } }],
          })
          .run()
        return
      }

      editor.chain().focus().extendMarkRange('link').setLink({ href: url }).run()
    },
    unsetLink() {
      editor.chain().focus().extendMarkRange('link').unsetLink().run()
    },
    setImage(relativePath: string, alt?: string, width?: number) {
      editor
        .chain()
        .focus()
        .setImage({ src: relativePath, alt: alt ?? '' })
        .updateAttributes('image', { width: width ?? null })
        .run()
    },
    getImageWidth() {
      const width = editor.getAttributes('image').width as unknown
      return typeof width === 'number' ? width : null
    },
    setImageWidth(width: number | null) {
      editor.chain().focus().updateAttributes('image', { width }).run()
    },
    getImageAlign() {
      const align = editor.getAttributes('image').align as unknown
      return align === 'left' || align === 'right' || align === 'center' ? align : 'center'
    },
    setImageAlign(align: 'left' | 'center' | 'right') {
      editor.chain().focus().updateAttributes('image', { align }).run()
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
