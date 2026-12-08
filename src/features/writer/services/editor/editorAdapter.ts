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

  /** 查找文本并选中；返回是否找到。 */
  findText(query: string, direction?: 'next' | 'prev'): boolean
  /** 替换当前匹配或下一个匹配；返回是否替换。 */
  replaceText(query: string, replacement: string): boolean
  /** 替换全部匹配；返回替换数量。 */
  replaceAll(query: string, replacement: string): number
  /** 统计匹配数量。 */
  countMatches(query: string): number
  /** 基础排版：合并连续空段落、去掉首尾空段落；返回清理数量。 */
  tidyParagraphs(): number
  /** 高亮全部匹配；返回匹配数量。 */
  highlightMatches(query: string): number
  /** 清除匹配高亮。 */
  clearMatchHighlights(): void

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
