import * as pdfjsLib from 'pdfjs-dist'
import pdfWorkerUrl from 'pdfjs-dist/build/pdf.worker.min.mjs?url'
import type { PDFDocumentProxy, RenderTask } from 'pdfjs-dist'
import type { ReaderLocation, ReaderTocItem, ReaderSearchMatch } from './readerTypes'
import { pdfProgress } from './readerUtils'
import { rangeFromTextOffsets } from './pdfText'
import { findTextMatches, makeSnippet } from './textSearch'
import { applyContentColors, defaultContentColorSettings } from './termHighlights'
import type { ContentColorSettings, TermHighlight } from '@/types/app'

pdfjsLib.GlobalWorkerOptions.workerSrc = pdfWorkerUrl

const MIN_ZOOM = 0.5
const MAX_ZOOM = 3

/**
 * pdf.js 按需加载的 CMap / 标准字体 / wasm / ICC 资源。
 * 中文等 CJK PDF 缺少 CMap 时只能解出零星字符，页面也会渲染成空白。
 */
function pdfjsResources() {
  const base = new URL(`${import.meta.env.BASE_URL}pdfjs/`, document.baseURI).href

  return {
    cMapUrl: `${base}cmaps/`,
    cMapPacked: true,
    standardFontDataUrl: `${base}standard_fonts/`,
    wasmUrl: `${base}wasm/`,
    iccUrl: `${base}iccs/`,
  }
}

export interface PdfHighlightOverlay {
  page: number
  start: number
  length: number
  fill: string
}

export interface PdfMetadata {
  title: string | null
  author: string | null
  subject: string | null
  keywords: string | null
  creator: string | null
  producer: string | null
  creationDate: string | null
  modificationDate: string | null
}

interface PdfSearchHighlight {
  page: number
  start: number
  length: number
  fill: string
}

export class PdfReaderAdapter {
  private doc: PDFDocumentProxy | null = null
  private page = 1
  private container: HTMLElement | null = null
  private handler: ((location: ReaderLocation) => void) | null = null
  private renderToken = 0
  private zoom = 1
  private rotation = 0
  private outline: ReaderTocItem[] | null = null
  private outlinePromise: Promise<ReaderTocItem[]> | null = null
  private pageShell: HTMLElement | null = null
  private textLayer: HTMLElement | null = null
  private canvas: HTMLCanvasElement | null = null
  private renderTask: RenderTask | null = null
  private textTask: { cancel: () => void } | null = null
  private highlightItems: PdfHighlightOverlay[] = []
  private pageTextCache = new Map<number, string>()
  private searchHighlight: PdfSearchHighlight | null = null
  private termHighlights: TermHighlight[] = []
  private contentColorSettings: ContentColorSettings = defaultContentColorSettings
  private termColorSource: Element | null = null

  async open(url: string, container: HTMLElement): Promise<void> {
    this.destroy()
    this.container = container
    this.outline = null
    this.outlinePromise = null

    const doc = await pdfjsLib.getDocument({ url, ...pdfjsResources() }).promise

    if (this.container !== container) {
      void doc.destroy()
      return
    }

    this.doc = doc
    this.page = 1
    await this.render()
  }

  getPageCount(): number {
    return this.doc?.numPages ?? 0
  }

  getPage(): number {
    return this.page
  }

  getZoom(): number {
    return this.zoom
  }

  setZoom(zoom: number): void {
    const next = Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, Math.round(zoom * 100) / 100))

    if (next === this.zoom) return

    this.zoom = next
    void this.render()
  }

  getRotation(): number {
    return this.rotation
  }

  estimatePageCharacters(pages: number): number {
    if (pages <= 0) return 0

    const current = this.textLayer?.textContent?.length ?? 0
    const average = current > 0 ? current : 800

    return pages * average
  }

  setRotation(rotation: number): void {
    const next = ((Math.round(rotation / 90) * 90) % 360 + 360) % 360

    if (next === this.rotation) return

    this.rotation = next
    void this.render()
  }

  async getMetadata(): Promise<PdfMetadata | null> {
    const doc = this.doc

    if (!doc) return null

    try {
      const { info } = await doc.getMetadata()
      const read = (key: string): string | null => {
        const value = (info as Record<string, unknown> | undefined)?.[key]
        if (typeof value !== 'string') return null
        const trimmed = value.trim()
        return trimmed.length > 0 ? trimmed : null
      }

      return {
        title: read('Title'),
        author: read('Author'),
        subject: read('Subject'),
        keywords: read('Keywords'),
        creator: read('Creator'),
        producer: read('Producer'),
        creationDate: read('CreationDate'),
        modificationDate: read('ModDate'),
      }
    } catch {
      return null
    }
  }

  setHighlights(items: PdfHighlightOverlay[]): void {
    this.highlightItems = items
    this.paintHighlights()
  }

  setSearchHighlight(
    item: { page: number; start: number; length: number; fill: string } | null,
  ): void {
    this.searchHighlight = item
    this.paintHighlights()
  }

  setContentColors(
    groups: TermHighlight[],
    settings: ContentColorSettings,
    colorSource: Element | null = null,
  ): void {
    this.termHighlights = groups
    this.contentColorSettings = settings
    this.termColorSource = colorSource
    this.paintTermHighlights()
  }

  private paintTermHighlights(): void {
    if (!this.textLayer) return

    applyContentColors(
      this.textLayer,
      this.termHighlights,
      this.contentColorSettings,
      this.termColorSource,
    )
  }

  async search(query: string, limit = 200): Promise<ReaderSearchMatch[]> {
    const doc = this.doc
    const needle = query.trim()

    if (!doc || !needle) return []

    const matches: ReaderSearchMatch[] = []

    for (
      let pageNumber = 1;
      pageNumber <= doc.numPages && matches.length < limit;
      pageNumber += 1
    ) {
      const text = await this.getPageText(pageNumber)

      for (const found of findTextMatches(text, needle, limit - matches.length)) {
        matches.push({
          id: `pdf-${pageNumber}-${found.offset}`,
          locator: {
            type: 'pdf',
            page: pageNumber,
            start: found.offset,
            length: found.length,
          },
          snippet: makeSnippet(text, found.offset, found.length),
          label: `第 ${pageNumber} 页`,
        })
      }
    }

    return matches
  }

  scrollToOffset(offset: number): void {
    const container = this.container
    const textLayer = this.textLayer

    if (!container || !textLayer) return

    const range = rangeFromTextOffsets(textLayer, offset, offset + 1)

    if (!range) return

    const containerRect = container.getBoundingClientRect()
    const rect = range.getBoundingClientRect()

    container.scrollTop += rect.top - containerRect.top - 80
  }

  async getOutline(): Promise<ReaderTocItem[]> {
    if (this.outline) return this.outline

    if (!this.doc) return []

    if (!this.outlinePromise) {
      this.outlinePromise = this.resolveOutline(this.doc)
    }

    this.outline = await this.outlinePromise
    return this.outline
  }

  async goToPage(page: number): Promise<void> {
    const count = this.getPageCount()

    if (count <= 0) return

    const next = Math.min(count, Math.max(1, Math.round(page)))

    if (next === this.page && this.container?.childElementCount) {
      return
    }

    this.page = next
    await this.render()
  }

  async next(): Promise<void> {
    await this.goToPage(this.page + 1)
  }

  async prev(): Promise<void> {
    await this.goToPage(this.page - 1)
  }

  currentLocation(): ReaderLocation | null {
    if (!this.doc) return null
    return this.location()
  }

  onLocationChange(handler: (location: ReaderLocation) => void): () => void {
    this.handler = handler

    return () => {
      if (this.handler === handler) {
        this.handler = null
      }
    }
  }

  destroy(): void {
    this.handler = null
    this.renderToken += 1
    this.outline = null
    this.outlinePromise = null
    this.renderTask?.cancel()
    this.renderTask = null
    this.textTask?.cancel()
    this.textTask = null
    this.pageShell = null
    this.textLayer = null
    this.highlightItems = []
    this.searchHighlight = null
    this.termHighlights = []
    this.pageTextCache.clear()
    const doc = this.doc
    this.doc = null
    this.container?.replaceChildren()
    this.container = null
    this.canvas = null

    if (doc) {
      void doc.destroy()
    }
  }

  private async resolveOutline(doc: PDFDocumentProxy): Promise<ReaderTocItem[]> {
    const raw = await doc.getOutline().catch(() => null)

    if (!raw) return []

    const items: ReaderTocItem[] = []
    const seen = new Set<string>()
    let sequence = 0

    const resolvePage = async (dest: string | unknown[] | null): Promise<number | null> => {
      if (!dest) return null

      try {
        const resolved = typeof dest === 'string' ? await doc.getDestination(dest) : dest

        if (!Array.isArray(resolved) || resolved.length === 0) return null

        const first = resolved[0]

        if (typeof first === 'number' && Number.isInteger(first)) {
          return first + 1
        }

        const index = await doc.getPageIndex(
          first as Parameters<PDFDocumentProxy['getPageIndex']>[0],
        )
        return Number.isFinite(index) ? index + 1 : null
      } catch {
        return null
      }
    }

    const walk = async (nodes: NonNullable<typeof raw>, level: number): Promise<void> => {
      for (const node of nodes) {
        const page = await resolvePage(node.dest)
        const title = typeof node.title === 'string' ? node.title.trim() : ''

        if (page !== null && title) {
          const id = `pdf-${sequence}`
          sequence += 1

          if (!seen.has(id)) {
            seen.add(id)
            items.push({ id, label: title, href: String(page), level })
          }
        }

        if (node.items?.length) {
          await walk(node.items, level + 1)
        }
      }
    }

    await walk(raw, 0)
    return items
  }

  private location(): ReaderLocation {
    const count = this.getPageCount()

    return {
      locator: { type: 'pdf', page: this.page },
      percentage: pdfProgress(this.page, count),
    }
  }

  private async render(): Promise<void> {
    const doc = this.doc
    const container = this.container

    if (!doc || !container) return

    // 新的翻页 / 缩放会取代旧渲染；先取消旧任务，避免多个整页渲染同时占用内存。
    this.renderTask?.cancel()
    this.renderTask = null

    const token = ++this.renderToken
    this.textTask?.cancel()
    this.textTask = null
    const page = await doc.getPage(this.page)

    if (token !== this.renderToken || this.doc !== doc) return

    const base = page.getViewport({ scale: 1 })
    const rotated = this.rotation % 180 !== 0
    const baseWidth = rotated ? base.height : base.width
    const available = Math.max(320, container.clientWidth - 32)
    const fitScale = Math.min(2.5, Math.max(0.5, available / baseWidth))
    const viewport = page.getViewport({
      scale: Math.min(6, Math.max(0.5, fitScale * this.zoom)),
      rotation: page.rotate + this.rotation,
    })
    const ratio = window.devicePixelRatio || 1
    // 复用同一个 canvas，避免每次翻页都分配一块新的整页位图。
    const canvas = this.canvas ?? document.createElement('canvas')
    this.canvas = canvas

    canvas.width = Math.floor(viewport.width * ratio)
    canvas.height = Math.floor(viewport.height * ratio)
    canvas.style.width = '100%'
    canvas.style.height = '100%'
    canvas.className = 'block bg-white shadow-sm'

    const shell = document.createElement('div')
    shell.className = 'pdf-page-shell mx-auto'
    shell.dataset.pdfPage = String(this.page)
    shell.style.width = `${Math.floor(viewport.width)}px`
    shell.style.height = `${Math.floor(viewport.height)}px`
    shell.style.setProperty('--total-scale-factor', String(viewport.scale))
    shell.style.setProperty('--scale-factor', String(viewport.scale))
    shell.append(canvas)

    const textLayer = document.createElement('div')
    textLayer.className = 'textLayer'
    shell.append(textLayer)

    this.pageShell = shell
    this.textLayer = textLayer
    container.replaceChildren(shell)

    const params: Parameters<typeof page.render>[0] = { canvas, viewport }

    if (ratio !== 1) {
      params.transform = [ratio, 0, 0, ratio, 0, 0]
    }

    const renderTask = page.render(params)
    this.renderTask = renderTask

    try {
      await renderTask.promise
    } catch (error) {
      // 被下一次渲染取消属于正常流程，不再更新页面状态。
      if (error instanceof pdfjsLib.RenderingCancelledException) {
        return
      }

      throw error
    } finally {
      if (this.renderTask === renderTask) {
        this.renderTask = null
      }
    }

    if (token !== this.renderToken || this.doc !== doc) return

    try {
      const task = new pdfjsLib.TextLayer({
        textContentSource: page.streamTextContent(),
        container: textLayer,
        viewport,
      })
      this.textTask = task
      await task.render()
    } catch {
      // 文本层失败时仍保留 canvas 阅读。
    }

    if (token !== this.renderToken || this.doc !== doc) return

    this.paintHighlights()
    this.paintTermHighlights()
    this.handler?.(this.location())
  }

  private async getPageText(pageNumber: number): Promise<string> {
    const cached = this.pageTextCache.get(pageNumber)

    if (cached !== undefined) return cached

    const doc = this.doc

    if (!doc) return ''

    const page = await doc.getPage(pageNumber)
    const content = await page.getTextContent()
    const text = content.items
      .map((item) => ('str' in item && typeof item.str === 'string' ? item.str : ''))
      .join('')

    if (this.doc === doc) {
      this.pageTextCache.set(pageNumber, text)
    }

    return text
  }

  private paintHighlights(): void {
    const shell = this.pageShell
    const textLayer = this.textLayer

    if (!shell || !textLayer) return

    shell.querySelector('.pdf-highlight-layer')?.remove()

    const layer = document.createElement('div')
    layer.className = 'pdf-highlight-layer'
    const shellRect = shell.getBoundingClientRect()
    const items: Array<PdfHighlightOverlay & { search?: boolean }> = [...this.highlightItems]

    if (this.searchHighlight) {
      items.push({ ...this.searchHighlight, search: true })
    }

    for (const item of items) {
      if (item.page !== this.page) continue

      const range = rangeFromTextOffsets(textLayer, item.start, item.start + item.length)

      if (!range) continue

      for (const rect of range.getClientRects()) {
        if (rect.width <= 0 || rect.height <= 0) continue

        const box = document.createElement('div')
        box.className = item.search ? 'pdf-highlight-box pdf-search-box' : 'pdf-highlight-box'
        box.style.left = `${rect.left - shellRect.left}px`
        box.style.top = `${rect.top - shellRect.top}px`
        box.style.width = `${rect.width}px`
        box.style.height = `${rect.height}px`
        box.style.backgroundColor = item.fill
        layer.append(box)
      }
    }

    if (layer.childElementCount > 0) {
      shell.insertBefore(layer, textLayer)
    }
  }
}
