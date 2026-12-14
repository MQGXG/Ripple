import ePub from 'epubjs'
import type { Book, Contents, Rendition } from 'epubjs'
import type { Location as EpubLocation } from 'epubjs'
import type {
  ReaderAdapter,
  ReaderContentStyle,
  ReaderFlow,
  ReaderSpread,
  ReaderLocation,
  ReaderLocator,
  ReaderOpenOptions,
  ReaderParagraph,
  ReaderSearchMatch,
  ReaderSelection,
  ReaderTocItem,
} from './readerTypes'
import { buildEpubReaderCss } from './readerStyles'
import { flattenToc, toReaderLocation } from './readerUtils'
import { makeSnippet } from './textSearch'
import { applyContentColors, defaultContentColorSettings } from './termHighlights'
import type { ContentColorSettings, TermHighlight } from '@/types/app'

interface EpubSearchSection {
  href: string
  document?: Document
  load: (request?: () => Promise<unknown>) => Promise<Document>
  cfiFromRange: (range: Range) => string
}

export type {
  ReaderAdapter,
  ReaderContentStyle,
  ReaderLocation,
  ReaderLocator,
  ReaderParagraph,
  ReaderSearchMatch,
  ReaderSelection,
  ReaderSelectionRect,
  ReaderTocItem,
} from './readerTypes'
export { clampPercentage, flattenToc } from './readerUtils'

function selectionRect(contents: Contents): ReaderSelection['rect'] {
  const selection = contents.window.getSelection()

  if (!selection || selection.rangeCount === 0) return undefined

  const range = selection.getRangeAt(0)
  const rect = range.getBoundingClientRect()
  const frame = contents.window.frameElement as HTMLElement | null
  const frameRect = frame?.getBoundingClientRect()

  if (!frameRect || rect.width === 0) return undefined

  return {
    left: frameRect.left + rect.left,
    top: frameRect.top + rect.top,
    right: frameRect.left + rect.right,
    bottom: frameRect.top + rect.bottom,
    width: rect.width,
    height: rect.height,
  }
}

/**
 * epub.js 的唯一接入点。页面与业务层只依赖 ReaderAdapter，
 * 换引擎时替换本类，不扩散到阅读页。
 */
export class EpubReaderAdapter implements ReaderAdapter {
  private book: Book | null = null
  private rendition: Rendition | null = null
  private container: HTMLElement | null = null
  private flow: ReaderFlow = 'paginated'
  private spread: ReaderSpread = 'single'
  private toc: ReaderTocItem[] = []
  private handler: ((location: ReaderLocation) => void) | null = null
  private readerStyle: ReaderContentStyle | null = null
  private themeRegistered = false
  private locationsReady = false
  private searchHighlight: string | null = null
  private termHighlights: TermHighlight[] = []
  private contentColorSettings: ContentColorSettings = defaultContentColorSettings
  private termColorSource: Element | null = null
  private wheelInterceptor: ((event: WheelEvent) => boolean) | null = null

  async open(
    url: string,
    container: HTMLElement,
    options?: ReaderOpenOptions,
  ): Promise<void> {
    this.destroy()
    this.locationsReady = false
    this.container = container
    this.flow = options?.flow ?? 'paginated'
    this.spread = options?.spread ?? 'single'

    const book = ePub(url)
    this.book = book
    await book.ready

    const navigation = await book.loaded.navigation
    this.toc = flattenToc(navigation.toc)
    this.createRendition()
    await this.rendition?.display()
    this.disableScrollAnchoring()
    this.applyReaderStyle()

    // locations 用于把 CFI 换算成全书百分比。生成完成后重新上报一次当前位置，
    // 让百分比从 0 更新为真实值；失败不影响阅读。
    void book.locations
      .generate(1024)
      .then(() => {
        if (this.book !== book) return

        this.locationsReady = true

        const current = this.currentLocation()

        if (current) {
          this.handler?.(current)
        }
      })
      .catch(() => {
        if (this.book === book) {
          this.locationsReady = true
        }
      })
  }

  private createRendition(): Rendition | null {
    if (!this.book || !this.container) return null

    const spread = this.spread === 'double' ? 'auto' : 'none'

    const rendition = this.book.renderTo(this.container, {
      width: '100%',
      height: '100%',
      flow: this.flow === 'scrolled' ? 'scrolled' : 'paginated',
      manager: this.flow === 'scrolled' ? 'continuous' : 'default',
      spread,
      minSpreadWidth: 1000,
    })
    this.rendition = rendition
    this.bindRendition(rendition)

    return rendition
  }

  /**
   * 连续滚动时禁用浏览器自动滚动锚定（overflow-anchor）。
   * epub.js 的 continuous manager 在向上 prepend 章节后已经通过 counter()
   * 手动补偿插入高度；WebView2/Chromium 的滚动锚定会再补偿一次，
   * 导致滚动位置被双倍偏移、向上跨章时回弹到后面的章节。
   */
  private disableScrollAnchoring(): void {
    if (this.flow !== 'scrolled') return

    const container = this.scrollElement()

    if (container) {
      container.style.overflowAnchor = 'none'
    }
  }

  private bindRendition(rendition: Rendition): void {
    rendition.on('rendered', (_section: unknown, view: { document: Document }) => {
      applyContentColors(
        view.document,
        this.termHighlights,
        this.contentColorSettings,
        this.termColorSource,
      )
      view.document.addEventListener('contextmenu', (event) => event.preventDefault())
      view.document.addEventListener('keydown', (event) => {
        if (event.isComposing) return

        window.dispatchEvent(
          new KeyboardEvent('keydown', {
            key: event.key,
            code: event.code,
            ctrlKey: event.ctrlKey,
            metaKey: event.metaKey,
            altKey: event.altKey,
            shiftKey: event.shiftKey,
            repeat: event.repeat,
            bubbles: true,
          }),
        )
      })
      view.document.addEventListener('pointermove', (event) => {
        const frame = view.document.defaultView?.frameElement as HTMLElement | null
        const rect = frame?.getBoundingClientRect()

        if (!rect) return

        window.dispatchEvent(
          new CustomEvent('ripple-reader-pointermove', {
            detail: { clientX: rect.left + event.clientX, clientY: rect.top + event.clientY },
          }),
        )
      })
      view.document.addEventListener('pointerleave', () => {
        window.dispatchEvent(new CustomEvent('ripple-reader-pointerleave'))
      })
      view.document.addEventListener('pointerdown', () => {
        window.dispatchEvent(new CustomEvent('ripple-reader-pointerdown'))
      })
      view.document.addEventListener(
        'wheel',
        (event) => {
          window.dispatchEvent(new CustomEvent('ripple-reader-wheel'))

          // 阅读尺等自定义滚轮逻辑接管时才阻止默认滚动。
          if (this.wheelInterceptor?.(event)) event.preventDefault()
        },
        { passive: false },
      )
      this.applyReaderStyle()
    })

    rendition.on('relocated', (location: EpubLocation) => {
      // locations 未就绪时百分比恒为 0，先不上报，避免覆盖已保存的进度。
      if (!this.locationsReady) return

      const mapped = this.mapLocation(location)

      if (mapped) {
        this.handler?.(mapped)
      }
    })
  }

  async setFlow(flow: ReaderFlow): Promise<void> {
    if (this.flow === flow || !this.book || !this.container) {
      this.flow = flow
      return
    }

    const wasScrolled = this.flow === 'scrolled'
    const current = this.currentLocation()
    let cfi = current?.locator.type === 'epub' ? current.locator.cfi : null

    // 连续滚动时 currentLocation 可能仍指向首个可见 section；
    // 用滚动比例换算 CFI，切回翻页时保持在相近位置。
    if (wasScrolled) {
      const scrolledCfi = this.scrolledCfi()
      if (scrolledCfi) cfi = scrolledCfi
    }

    this.flow = flow
    this.rendition?.destroy()
    this.rendition = null
    this.themeRegistered = false
    this.searchHighlight = null
    const rendition = this.createRendition()
    this.applyReaderStyle()

    if (!rendition) return

    if (cfi) await rendition.display(cfi)
    else await rendition.display()
    this.disableScrollAnchoring()
  }

  async setSpread(spread: ReaderSpread): Promise<void> {
    if (this.spread === spread || !this.book || !this.container) {
      this.spread = spread
      return
    }

    const current = this.currentLocation()
    let cfi = current?.locator.type === 'epub' ? current.locator.cfi : null

    // 连续滚动时用滚动比例换算 CFI，切换单页/双页后保持相近位置。
    if (this.flow === 'scrolled') {
      const scrolledCfi = this.scrolledCfi()
      if (scrolledCfi) cfi = scrolledCfi
    }

    this.spread = spread
    this.rendition?.destroy()
    this.rendition = null
    this.themeRegistered = false
    this.searchHighlight = null
    const rendition = this.createRendition()
    this.applyReaderStyle()

    if (!rendition) return

    if (cfi) await rendition.display(cfi)
    else await rendition.display()
    this.disableScrollAnchoring()
  }

  private scrolledCfi(): string | null {
    const book = this.book

    if (!book || book.locations.length() === 0) return null

    const manager = (this.rendition as unknown as { manager?: { container?: HTMLElement } })
      .manager
    const container = manager?.container

    if (!container) return null

    const max = container.scrollHeight - container.clientHeight

    if (max <= 0) return null

    const ratio = Math.min(1, Math.max(0, container.scrollTop / max))

    return book.locations.cfiFromPercentage(ratio)
  }

  atEnd(): boolean {
    const items = this.spineItems()
    const index = this.currentSectionIndex()

    return items.length > 0 && index >= 0 && index >= items.length - 1
  }

  currentSectionIndex(): number {
    const current = this.rendition?.currentLocation()

    if (!current || current instanceof Promise) return -1

    const location = current as unknown as EpubLocation
    const href = location.end?.href ?? location.start?.href

    if (!href) return -1

    const target = href.split('#')[0]

    return this.spineItems().findIndex((item) => (item.href ?? '').split('#')[0] === target)
  }

  async nextSection(): Promise<boolean> {
    const items = this.spineItems()
    const next = items[this.currentSectionIndex() + 1]

    if (!next?.href || !this.rendition) return false

    await this.rendition.display(next.href)

    return true
  }

  async prevSection(): Promise<boolean> {
    const items = this.spineItems()
    const index = this.currentSectionIndex()
    const previous = index > 0 ? items[index - 1] : null

    if (!previous?.href || !this.rendition) return false

    await this.rendition.display(previous.href)

    return true
  }

  sectionCount(): number {
    return this.spineItems().length
  }

  sectionItems(): { index: number; label: string }[] {
    return this.spineItems().map((item, index) => ({
      index,
      label: this.labelForHref(item.href ?? '') || `第 ${index + 1} 节`,
    }))
  }

  setWheelInterceptor(interceptor: ((event: WheelEvent) => boolean) | null): void {
    this.wheelInterceptor = interceptor
  }

  private async loadSection(sectionIndex: number): Promise<EpubSearchSection | null> {
    const book = this.book
    const section = this.spineItems()[sectionIndex]

    if (!book || !section) return null

    try {
      await section.load(book.load.bind(book) as () => Promise<unknown>)
    } catch {
      return null
    }

    return section
  }

  async sectionText(sectionIndex: number): Promise<string | null> {
    const section = await this.loadSection(sectionIndex)

    return section?.document?.body?.textContent ?? null
  }

  async sectionLabel(sectionIndex: number): Promise<string | null> {
    const section = await this.loadSection(sectionIndex)
    const document = section?.document
    const body = document?.body

    if (!body) return null

    const heading = body.querySelector('h1, h2, h3')?.textContent?.trim()

    return heading || document?.title?.trim() || null
  }

  async cfiAtTextOffset(
    sectionIndex: number,
    offset: number,
    length = 1,
  ): Promise<string | null> {
    const section = await this.loadSection(sectionIndex)
    const document = section?.document

    if (!section || !document?.body) return null

    const nodes: Text[] = []
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT)
    let node = walker.nextNode() as Text | null

    while (node) {
      nodes.push(node)
      node = walker.nextNode() as Text | null
    }

    let remaining = Math.max(0, offset)
    let nodeIndex = -1

    for (let index = 0; index < nodes.length; index += 1) {
      const data = nodes[index].data

      if (remaining <= data.length) {
        nodeIndex = index
        break
      }

      remaining -= data.length
    }

    if (nodeIndex < 0) return null

    const startNode = nodes[nodeIndex]
    const startOffset = remaining
    let endNode = startNode
    let endOffset = startOffset + Math.max(1, length)

    while (endOffset > endNode.data.length && nodeIndex + 1 < nodes.length) {
      endOffset -= endNode.data.length
      nodeIndex += 1
      endNode = nodes[nodeIndex]
    }

    endOffset = Math.min(endOffset, endNode.data.length)

    try {
      const range = document.createRange()
      range.setStart(startNode, startOffset)
      range.setEnd(endNode, endOffset)
      return section.cfiFromRange(range)
    } catch {
      return null
    }
  }

  async listParagraphs(sectionIndex: number): Promise<ReaderParagraph[]> {
    const section = await this.loadSection(sectionIndex)

    if (!section) return []

    const document = section.document

    if (!document?.body) return []

    const paragraphs: ReaderParagraph[] = []
    const elements = document.body.querySelectorAll('p, blockquote, li, dd')

    elements.forEach((element) => {
      const text = element.textContent?.trim()

      if (!text) return

      let cfi: string | undefined

      try {
        const range = document.createRange()
        range.selectNodeContents(element)
        cfi = section.cfiFromRange(range)
      } catch {
        cfi = undefined
      }

      paragraphs.push({
        id: `epub-${sectionIndex}-${paragraphs.length}`,
        text,
        cfi,
      })
    })

    return paragraphs
  }

  async displayCfi(cfi: string): Promise<void> {
    await this.rendition?.display(cfi)
  }

  private spineItems(): EpubSearchSection[] {
    return (this.book?.spine as unknown as { spineItems?: EpubSearchSection[] }).spineItems ?? []
  }

  getToc(): ReaderTocItem[] {
    return this.toc.map((item) => ({ ...item }))
  }

  async search(query: string, limit = 200): Promise<ReaderSearchMatch[]> {
    const book = this.book
    const needle = query.trim().toLowerCase()

    if (!book || !needle) return []

    const spine = (book.spine as unknown as { spineItems?: EpubSearchSection[] }).spineItems ?? []
    const matches: ReaderSearchMatch[] = []

    for (const section of spine) {
      if (matches.length >= limit) break

      try {
        await section.load(book.load.bind(book) as () => Promise<unknown>)
        const sectionDocument = section.document
        const root = sectionDocument?.body ?? sectionDocument?.documentElement

        if (!sectionDocument || !root) continue

        const walker = sectionDocument.createTreeWalker(root, 4)
        let node = walker.nextNode()

        while (node && matches.length < limit) {
          const parentTag = (node.parentElement as Element | null)?.tagName

          if (parentTag !== 'SCRIPT' && parentTag !== 'STYLE' && parentTag !== 'NOSCRIPT') {
            const text = node.textContent ?? ''
            const lower = text.toLowerCase()
            let from = 0

            while (matches.length < limit) {
              const index = lower.indexOf(needle, from)

              if (index < 0) break

              const range = sectionDocument.createRange()
              range.setStart(node, index)
              range.setEnd(node, index + needle.length)

              try {
                const cfi = section.cfiFromRange(range)
                matches.push({
                  id: `epub-${section.href}-${matches.length}`,
                  locator: { type: 'epub', cfi, href: section.href },
                  snippet: makeSnippet(text, index, needle.length),
                  label: this.labelForHref(section.href),
                })
              } catch {
                // 无法生成 CFI 的命中跳过，不影响其他结果。
              }

              from = index + Math.max(1, needle.length)
            }
          }

          node = walker.nextNode()
        }
      } catch {
        // 单个章节加载失败时继续搜索其他章节。
      }
    }

    return matches
  }

  showSearchHighlight(cfi: string): void {
    const accent = this.readerStyle?.accent

    if (!accent) return

    this.clearSearchHighlight()
    this.rendition?.annotations.highlight(cfi, {}, undefined, 'ripple-search', {
      fill: accent,
      'fill-opacity': '0.35',
      'mix-blend-mode': 'multiply',
    })
    this.searchHighlight = cfi
  }

  clearSearchHighlight(): void {
    if (this.searchHighlight) {
      this.rendition?.annotations.remove(this.searchHighlight, 'highlight')
      this.searchHighlight = null
    }
  }

  private labelForHref(href: string): string {
    const target = href.split('#')[0]
    const item = this.toc.find(
      (entry) => entry.href === href || entry.href.split('#')[0] === target,
    )

    return item?.label ?? target.split('/').pop() ?? href
  }

  async display(locator: ReaderLocator): Promise<void> {
    if (locator.type !== 'epub') return
    await this.rendition?.display(locator.cfi)
  }

  async displayHref(href: string): Promise<void> {
    await this.rendition?.display(href)
  }

  async next(): Promise<void> {
    await this.rendition?.next()
  }

  async prev(): Promise<void> {
    await this.rendition?.prev()
  }

  isScrolled(): boolean {
    return this.flow === 'scrolled'
  }

  scrollElement(): HTMLElement | null {
    const manager = (this.rendition as unknown as { manager?: { container?: HTMLElement } })
      .manager

    return manager?.container ?? null
  }

  currentLocation(): ReaderLocation | null {
    if (!this.rendition) return null

    const current = this.rendition.currentLocation()

    if (!current || current instanceof Promise) return null

    return this.mapLocation(current as unknown as EpubLocation)
  }

  private mapLocation(location: EpubLocation): ReaderLocation | null {
    const book = this.book
    const start = location?.start

    if (!start?.cfi) return null

    let percentage = start.percentage

    if (book && book.locations.length() > 0) {
      percentage = book.locations.percentageFromCfi(start.cfi)
    }

    return toReaderLocation(location, percentage)
  }

  onLocationChange(handler: (location: ReaderLocation) => void): () => void {
    this.handler = handler

    return () => {
      if (this.handler === handler) {
        this.handler = null
      }
    }
  }

  onSelected(handler: (selection: ReaderSelection) => void): () => void {
    const rendition = this.rendition

    if (!rendition) return () => {}

    const listener = (cfiRange: string, contents: Contents) => {
      const text = contents.window.getSelection()?.toString().trim() ?? ''

      if (text) {
        handler({
          cfiRange,
          text,
          rect: selectionRect(contents),
        })
      }
    }

    rendition.on('selected', listener)

    return () => {
      rendition.off('selected', listener)
    }
  }

  setReaderStyle(style: ReaderContentStyle): void {
    this.readerStyle = style
    this.applyReaderStyle()
  }

  private applyReaderStyle(): void {
    if (!this.rendition || !this.readerStyle) return

    const theme = 'ripple-reader'
    this.rendition.themes.registerCss(theme, buildEpubReaderCss(this.readerStyle))

    if (!this.themeRegistered) {
      this.rendition.themes.select(theme)
      this.themeRegistered = true
      return
    }

    this.rendition.themes.update(theme)
  }

  setCursorHidden(hidden: boolean): void {
    const contents = this.rendition?.getContents() as Contents | Contents[] | undefined

    if (!contents) return

    const list = Array.isArray(contents) ? contents : [contents]

    for (const item of list) {
      if (item.document?.body) {
        item.document.body.style.cursor = hidden ? 'none' : ''
      }
    }
  }

  addHighlight(cfiRange: string, fill: string, onClick?: () => void): void {
    this.rendition?.annotations.highlight(cfiRange, {}, onClick, 'ripple-highlight', {
      fill,
      'fill-opacity': '0.35',
      'mix-blend-mode': 'multiply',
    })
  }

  removeHighlight(cfiRange: string): void {
    this.rendition?.annotations.remove(cfiRange, 'highlight')
  }

  clearSelection(): void {
    const contents = this.rendition?.getContents() as Contents | Contents[] | undefined

    if (!contents) return

    const list = Array.isArray(contents) ? contents : [contents]

    for (const item of list) {
      item.window.getSelection()?.removeAllRanges()
    }
  }

  setContentColors(
    groups: TermHighlight[],
    settings: ContentColorSettings,
    colorSource: Element | null = null,
  ): void {
    this.termHighlights = groups
    this.contentColorSettings = settings
    this.termColorSource = colorSource
    this.applyContentColorsToContents()
  }

  locateTerm(term: string): boolean {
    const contents = this.rendition?.getContents() as Contents | Contents[] | undefined

    if (!contents) return false

    const list = Array.isArray(contents) ? contents : [contents]
    const needle = term.trim().toLowerCase()

    if (!needle) return false

    for (const item of list) {
      const doc = item.document

      if (!doc?.body) continue

      const walker = doc.createTreeWalker(doc.body, 4)
      let node = walker.nextNode()

      while (node) {
        const text = node.textContent ?? ''
        const index = text.toLowerCase().indexOf(needle)

        if (index >= 0) {
          const range = doc.createRange()
          range.setStart(node, index)
          range.setEnd(node, index + needle.length)
          const selection = item.window.getSelection()
          selection?.removeAllRanges()
          selection?.addRange(range)
          const element = node.parentElement
          element?.scrollIntoView({ block: 'center' })
          return true
        }

        node = walker.nextNode()
      }
    }

    return false
  }

  private applyContentColorsToContents(): void {
    const contents = this.rendition?.getContents() as Contents | Contents[] | undefined

    if (!contents) return

    const list = Array.isArray(contents) ? contents : [contents]

    for (const item of list) {
      if (item.document) {
        applyContentColors(
          item.document,
          this.termHighlights,
          this.contentColorSettings,
          this.termColorSource,
        )
      }
    }
  }

  destroy(): void {
    this.handler = null
    this.termHighlights = []
    this.rendition?.destroy()
    this.book?.destroy()
    this.rendition = null
    this.book = null
    this.container = null
    this.toc = []
    this.themeRegistered = false
    this.locationsReady = false
    this.searchHighlight = null
  }
}
