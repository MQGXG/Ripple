import type { JSONContent } from '@tiptap/vue-3'

export type TipTapDoc = JSONContent

export interface EditorAdapterCallbacks {
  onUpdate?: () => void
  onSelectionChange?: () => void
  /** 文档内容因输入发生变化；粘贴 / 拖放会标记来源，便于上层只对逐字输入播放反馈。 */
  onTyping?: (event: EditorTypingEvent) => void
}

export interface EditorTypingEvent {
  /** 本次插入的文本；删除或仅插入节点时可能为空。 */
  text: string
  clientX: number
  clientY: number
  source: 'insert' | 'paste' | 'drop'
}

export interface EditorSelection {
  /** ProseMirror 文档位置；用于记录锚点，不保证与纯文本偏移一致。 */
  from: number
  to: number
  empty: boolean
  text: string
}

export interface SensitiveHighlightWord {
  word: string
  label: string
}

/** 正文角色高亮：同一角色的名称与已识别别名共用一种颜色。 */
export interface CharacterHighlightEntry {
  characterId: string
  name: string
  words: string[]
  color: string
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
  /** 当前选区；空选区时 text 为空字符串。 */
  getSelection(): EditorSelection
  /** 删除当前选区；空选区返回 false。 */
  deleteSelection(): boolean
  /** 在光标处插入纯文本，不做 HTML 解析。 */
  insertText(text: string): void
  selectAll(): void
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
  /** 标记敏感词；返回命中数量。 */
  setSensitiveHighlights(words: SensitiveHighlightWord[], highlightColor: string): number
  clearSensitiveHighlights(): void
  /** 标记正文中的角色名与已识别别名；返回命中数量。 */
  setCharacterHighlights(entries: CharacterHighlightEntry[]): number
  clearCharacterHighlights(): void

  isActive(name: string, attrs?: Record<string, unknown>): boolean
  canUndo(): boolean
  canRedo(): boolean
  undo(): void
  redo(): void

  toggleBold(): void
  toggleItalic(): void
  toggleUnderline(): void
  toggleStrike(): void
  /** 行内代码；代码块走 toggleCodeBlock。 */
  toggleCode(): void
  setHeading(level: 1 | 2 | 3): void
  /** 转回普通正文段落。 */
  setParagraph(): void
  /** 清除选区内的行内标记与块级格式。 */
  clearFormat(): void
  toggleBulletList(): void
  toggleOrderedList(): void
  toggleBlockquote(): void
  toggleCodeBlock(): void
  /** 插入带表头的基础表格。 */
  insertTable(rows: number, cols: number): void
  addTableRow(): void
  deleteTableRow(): void
  addTableColumn(): void
  deleteTableColumn(): void
  deleteTable(): void
  /** 当前选区的链接地址；不在链接内时返回 null。 */
  getLinkHref(): string | null
  setLink(url: string): void
  unsetLink(): void
  setImage(relativePath: string, alt?: string, width?: number): void
  /** 当前选中图片的显示宽度（百分比）；无宽度设置时返回 null。 */
  getImageWidth(): number | null
  setImageWidth(width: number | null): void
  /** 当前选中图片的块级对齐方式。 */
  getImageAlign(): 'left' | 'center' | 'right'
  setImageAlign(align: 'left' | 'center' | 'right'): void
  setHorizontalRule(): void
  /** 打字机模式：把光标所在行滚动到可视区域中部。 */
  centerCursor(): void
}

export type EditorAdapterFactory = (options: EditorAdapterOptions) => EditorAdapter
