import ePub from 'epubjs'
import type { Book, Contents, Rendition } from 'epubjs'
import type { Location as EpubLocation } from 'epubjs'
import type {
  ReaderAdapter,
  ReaderContentStyle,
  ReaderLocation,
  ReaderLocator,
  ReaderSelection,
  ReaderTocItem,
} from './readerTypes'
import { buildEpubReaderCss } from './readerStyles'
import { flattenToc, toReaderLocation } from './readerUtils'

export type {
  ReaderAdapter,
  ReaderContentStyle,
  ReaderLocation,
  ReaderLocator,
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
  private toc: ReaderTocItem[] = []
  private handler: ((location: ReaderLocation) => void) | null = null
  private readerStyle: ReaderContentStyle | null = null
  private themeRegistered = false
  private locationsReady = false

  async open(url: string, container: HTMLElement): Promise<void> {
    this.destroy()
    this.locationsReady = false

    const book = ePub(url)
    this.book = book
    await book.ready

    const navigation = await book.loaded.navigation
    this.toc = flattenToc(navigation.toc)

    const rendition = book.renderTo(container, {
      width: '100%',
      height: '100%',
      flow: 'paginated',
      spread: 'none',
    })
    this.rendition = rendition

    rendition.on('rendered', (_section: unknown, view: { document: Document }) => {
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

    await rendition.display()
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

  getToc(): ReaderTocItem[] {
    return this.toc.map((item) => ({ ...item }))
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

  destroy(): void {
    this.handler = null
    this.rendition?.destroy()
    this.book?.destroy()
    this.rendition = null
    this.book = null
    this.toc = []
    this.themeRegistered = false
    this.locationsReady = false
  }
}
