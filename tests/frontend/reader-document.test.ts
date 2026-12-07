import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }))

vi.mock('@/services/ipc/invoke', async (importOriginal) => {
  const actual = await importOriginal<typeof import('@/services/ipc/invoke')>()

  return { ...actual, invokeCommand: invoke }
})

import { useReaderDocument } from '@/features/reader/composables/useReaderDocument'

const detail = {
  id: 'book-1',
  title: '观澜',
  subtitle: null,
  authors: [],
  publisher: null,
  publishedAt: null,
  language: null,
  description: null,
  coverPath: null,
  format: 'txt',
  isFavorite: false,
  createdAt: '2026-01-01T00:00:00Z',
  updatedAt: '2026-01-01T00:00:00Z',
}

function file(format: string) {
  return {
    id: 'file-1',
    bookId: 'book-1',
    relativePath: `books/book-1/source.${format}`,
    originalFilename: `source.${format}`,
    fileFormat: format,
    mimeType: null,
    fileSize: 10,
    fileHash: 'hash',
    importedAt: '2026-01-01T00:00:00Z',
  }
}

function setup() {
  const openEpub = vi.fn(async () => {})
  const openPdf = vi.fn(async () => {})
  const openText = vi.fn(async () => {})
  const afterOpen = vi.fn(async () => {})

  return {
    openEpub,
    openPdf,
    openText,
    afterOpen,
    bridge: useReaderDocument({
      bookId: ref('book-1'),
      openEpub,
      openPdf,
      openText,
      afterOpen,
    }),
  }
}

describe('useReaderDocument', () => {
  beforeEach(() => {
    invoke.mockReset()
  })

  it('loads detail and dispatches epub files', async () => {
    invoke.mockImplementation(async (command: string) => {
      if (command === 'books_get') return detail
      if (command === 'books_get_files') return [file('epub')]
      return null
    })
    const { bridge, openEpub, afterOpen } = setup()

    await bridge.open()

    expect(bridge.detail.value?.id).toBe('book-1')
    expect(bridge.activeFile.value?.fileFormat).toBe('epub')
    expect(openEpub).toHaveBeenCalledWith('books/book-1/source.epub')
    expect(afterOpen).toHaveBeenCalledOnce()
    expect(bridge.loading.value).toBe(false)
    expect(bridge.error.value).toBeNull()
  })

  it('dispatches pdf and text formats', async () => {
    invoke.mockImplementation(async (command: string) => {
      if (command === 'books_get') return detail
      if (command === 'books_get_files') return [file('pdf')]
      return null
    })
    const pdfSetup = setup()
    await pdfSetup.bridge.open()
    expect(pdfSetup.openPdf).toHaveBeenCalledOnce()

    invoke.mockImplementation(async (command: string) => {
      if (command === 'books_get') return detail
      if (command === 'books_get_files') return [file('md')]
      return null
    })
    const textSetup = setup()
    await textSetup.bridge.open()
    expect(textSetup.openText).toHaveBeenCalledOnce()
  })

  it('reports an error when no readable file exists', async () => {
    invoke.mockImplementation(async (command: string) => {
      if (command === 'books_get') return detail
      if (command === 'books_get_files') return [file('docx')]
      return null
    })
    const { bridge, openEpub, openPdf, openText, afterOpen } = setup()

    await bridge.open()

    expect(bridge.error.value).toBe('这本书没有可读取的文件')
    expect(bridge.loading.value).toBe(false)
    expect(openEpub).not.toHaveBeenCalled()
    expect(openPdf).not.toHaveBeenCalled()
    expect(openText).not.toHaveBeenCalled()
    expect(afterOpen).not.toHaveBeenCalled()
  })

  it('surfaces initialization failures from afterOpen', async () => {
    invoke.mockImplementation(async (command: string) => {
      if (command === 'books_get') return detail
      if (command === 'books_get_files') return [file('txt')]
      return null
    })
    const { bridge } = setup()
    const failing = useReaderDocument({
      bookId: ref('book-1'),
      openEpub: async () => {},
      openPdf: async () => {},
      openText: async () => {},
      afterOpen: async () => {
        throw { code: 'SYSTEM_DATABASE_ERROR', message: '初始化失败' }
      },
    })

    await failing.open()
    expect(failing.error.value).toBe('初始化失败')

    await bridge.open()
    expect(bridge.error.value).toBeNull()
  })
})
