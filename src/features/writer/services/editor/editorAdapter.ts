import type { JSONContent } from '@tiptap/vue-3'

export type TipTapDoc = JSONContent

export interface EditorAdapterCallbacks {
  onUpdate?: () => void
  onSelectionChange?: () => void
}

export interface EditorAdapterOptions extends EditorAdapterCallbacks {
  element: HTMLElement
  content: TipTapDoc
  placeholder?: string
}

export interface EditorAdapter {
  destroy(): void
  getJSON(): TipTapDoc
  getText(): string
  setContent(content: TipTapDoc): void
  focus(): void

  isActive(name: string, attrs?: Record<string, unknown>): boolean
  canUndo(): boolean
  canRedo(): boolean
  undo(): void
  redo(): void

  toggleBold(): void
  toggleItalic(): void
  toggleStrike(): void
  setHeading(level: 1 | 2 | 3): void
  toggleBulletList(): void
  toggleOrderedList(): void
  toggleBlockquote(): void
  toggleCodeBlock(): void
  setLink(url: string): void
  unsetLink(): void
  setImage(relativePath: string, alt?: string): void
  setHorizontalRule(): void
  /** 打字机模式：把光标所在行滚动到可视区域中部。 */
  centerCursor(): void
}

export type EditorAdapterFactory = (options: EditorAdapterOptions) => EditorAdapter
