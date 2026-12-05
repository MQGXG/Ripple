import * as pdfjsLib from 'pdfjs-dist'
import pdfWorkerUrl from 'pdfjs-dist/build/pdf.worker.min.mjs?url'
import type { PDFDocumentProxy } from 'pdfjs-dist'
import type { ReaderLocation } from './readerTypes'
import { pdfProgress } from './readerUtils'

pdfjsLib.GlobalWorkerOptions.workerSrc = pdfWorkerUrl

export class PdfReaderAdapter {
  private doc: PDFDocumentProxy | null = null
  private page = 1
  private container: HTMLElement | null = null
  private handler: ((location: ReaderLocation) => void) | null = null
  private renderToken = 0

  async open(url: string, container: HTMLElement): Promise<void> {
    this.destroy()
    this.container = container

    const doc = await pdfjsLib.getDocument({ url }).promise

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
    const doc = this.doc
    this.doc = null
    this.container?.replaceChildren()
    this.container = null

    if (doc) {
      void doc.destroy()
    }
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

    const token = ++this.renderToken
    const page = await doc.getPage(this.page)

    if (token !== this.renderToken || this.doc !== doc) return

    const base = page.getViewport({ scale: 1 })
    const available = Math.max(320, container.clientWidth - 32)
    const scale = Math.min(2.5, Math.max(0.5, available / base.width))
    const viewport = page.getViewport({ scale })
    const ratio = window.devicePixelRatio || 1
    const canvas = document.createElement('canvas')

    canvas.width = Math.floor(viewport.width * ratio)
    canvas.height = Math.floor(viewport.height * ratio)
    canvas.style.width = `${Math.floor(viewport.width)}px`
    canvas.style.height = `${Math.floor(viewport.height)}px`
    canvas.className = 'mx-auto block bg-white shadow-sm'

    const params: Parameters<typeof page.render>[0] = { canvas, viewport }

    if (ratio !== 1) {
      params.transform = [ratio, 0, 0, ratio, 0, 0]
    }

    await page.render(params).promise

    if (token !== this.renderToken || this.doc !== doc) return

    container.replaceChildren(canvas)
    this.handler?.(this.location())
  }
}
