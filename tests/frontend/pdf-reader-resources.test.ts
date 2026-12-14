import { describe, expect, it, vi } from 'vitest'

const getDocument = vi.hoisted(() => vi.fn())

vi.mock('pdfjs-dist', () => ({
  GlobalWorkerOptions: {},
  getDocument,
  RenderingCancelledException: class extends Error {},
  TextLayer: class {
    async render() {
      return undefined
    }
  },
}))

vi.mock('pdfjs-dist/build/pdf.worker.min.mjs?url', () => ({ default: '/pdf.worker.min.mjs' }))

import { PdfReaderAdapter } from '@/features/reader/services/pdfReader'

function fakeDocument() {
  const page = {
    rotate: 0,
    getViewport: ({ scale = 1 }: { scale?: number } = {}) => ({
      width: 600 * scale,
      height: 800 * scale,
      scale,
    }),
    render: () => ({ promise: Promise.resolve(), cancel: vi.fn() }),
    streamTextContent: () => ({}),
  }

  return {
    numPages: 1,
    getPage: vi.fn(async () => page),
    destroy: vi.fn(),
  }
}

describe('PdfReaderAdapter 资源加载', () => {
  it('打开 PDF 时传入 CMap、标准字体、wasm 与 ICC 资源地址', async () => {
    const doc = fakeDocument()
    getDocument.mockReturnValue({ promise: Promise.resolve(doc) })

    const container = document.createElement('div')
    const adapter = new PdfReaderAdapter()

    await adapter.open('http://asset.localhost/books/demo/a.pdf', container)

    expect(getDocument).toHaveBeenCalledWith(
      expect.objectContaining({
        url: 'http://asset.localhost/books/demo/a.pdf',
        cMapPacked: true,
        cMapUrl: expect.stringMatching(/\/pdfjs\/cmaps\/$/),
        standardFontDataUrl: expect.stringMatching(/\/pdfjs\/standard_fonts\/$/),
        wasmUrl: expect.stringMatching(/\/pdfjs\/wasm\/$/),
        iccUrl: expect.stringMatching(/\/pdfjs\/iccs\/$/),
      }),
    )
  })
})
