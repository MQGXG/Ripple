export interface ReaderParagraph {
  id: string
  text: string
  cfi?: string
  start?: number
}

export type ReaderFlow = 'paginated' | 'scrolled'

/** 翻页模式下的页面布局：单页或双页。 */
export type ReaderSpread = 'single' | 'double'

export interface ReaderOpenOptions {
  flow?: ReaderFlow
  spread?: ReaderSpread
}

export type ReaderLocator =
  | {
      type: 'epub'
      cfi: string
      href?: string
    }
  | {
      type: 'text'
      chapter: number
      offset: number
      length?: number
    }
  | {
      type: 'pdf'
      page: number
      start?: number
      length?: number
    }

export interface ReaderLocation {
  locator: ReaderLocator
  percentage: number
}

export interface ReaderContentStyle {
  background: string
  text: string
  heading: string
  accent: string
  selection: string
  fontFamily: string
  fontSize: number
  fontWeight: number
  overrideBookFont: boolean
  letterSpacing: number
  lineHeight: number
  pageWidth: number
  horizontalInset: number
  verticalInset: number
  paragraphSpacing: number
  firstLineIndent: number
  wordSpacing: number
  textAlign: 'left' | 'justify'
  cjkWrapOptimize: boolean
  hideScrollbar: boolean
  transparentBackground: boolean
  topInset: number
  bottomInset: number
}

export interface ReaderTocItem {
  id: string
  label: string
  href: string
  level: number
}

export interface ReaderSearchMatch {
  id: string
  locator: ReaderLocator
  snippet: string
  label: string
}

export interface ReaderSelectionRect {
  left: number
  top: number
  right: number
  bottom: number
  width: number
  height: number
}

export interface ReaderSelection {
  cfiRange?: string
  text: string
  rect?: ReaderSelectionRect
  locator?: ReaderLocator
}

export interface ReaderAdapter {
  open(url: string, container: HTMLElement, options?: ReaderOpenOptions): Promise<void>
  getToc(): ReaderTocItem[]
  display(locator: ReaderLocator): Promise<void>
  displayHref(href: string): Promise<void>
  next(): Promise<void>
  prev(): Promise<void>
  setFlow?(flow: ReaderFlow): Promise<void>
  atEnd?(): boolean
  currentSectionIndex?(): number
  nextSection?(): Promise<boolean>
  prevSection?(): Promise<boolean>
  sectionCount?(): number
  listParagraphs?(sectionIndex: number): Promise<ReaderParagraph[]>
  sectionText?(sectionIndex: number): Promise<string | null>
  sectionLabel?(sectionIndex: number): Promise<string | null>
  cfiAtTextOffset?(sectionIndex: number, offset: number, length?: number): Promise<string | null>
  displayCfi?(cfi: string): Promise<void>
  currentLocation(): ReaderLocation | null
  onLocationChange(handler: (location: ReaderLocation) => void): () => void
  onSelected(handler: (selection: ReaderSelection) => void): () => void
  setReaderStyle(style: ReaderContentStyle): void
  setCursorHidden?(hidden: boolean): void
  addHighlight(cfiRange: string, fill: string, onClick?: () => void): void
  removeHighlight(cfiRange: string): void
  clearSelection(): void
  destroy(): void
}
