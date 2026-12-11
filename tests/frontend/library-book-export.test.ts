import { beforeEach, describe, expect, it, vi } from 'vitest'

const { invokeCommand } = vi.hoisted(() => ({
  invokeCommand: vi.fn(),
}))

vi.mock('@/services/ipc/invoke', () => ({ invokeCommand }))

import {
  bookFileFilter,
  exportBookFile,
  readableBookFile,
} from '@/features/library/services/books'
import { Commands } from '@/services/ipc/commands'
import type { BookFile } from '@/types/app'

function file(overrides: Partial<BookFile>): BookFile {
  return {
    id: 'file-1',
    bookId: 'book-1',
    relativePath: 'books/book-1/book.epub',
    originalFilename: 'book.epub',
    fileFormat: 'epub',
    mimeType: null,
    fileSize: 1024,
    fileHash: 'hash',
    importedAt: '2026-01-01T00:00:00Z',
    ...overrides,
  }
}

describe('书库原文件导出', () => {
  beforeEach(() => {
    invokeCommand.mockReset()
  })

  it('调用 books_export_file 并返回落盘路径', async () => {
    invokeCommand.mockResolvedValueOnce({
      path: 'C:/tmp/book.epub',
      bytes: 1024,
    })

    const result = await exportBookFile('book-1', 'C:/tmp/book.epub')

    expect(invokeCommand).toHaveBeenCalledWith(Commands.booksExportFile, {
      input: { id: 'book-1', path: 'C:/tmp/book.epub' },
    })
    expect(result).toEqual({ path: 'C:/tmp/book.epub', bytes: 1024 })
  })

  it('优先选择可读格式的文件', () => {
    const selected = readableBookFile([
      file({ id: 'unknown', fileFormat: 'zip', originalFilename: 'book.zip' }),
      file({ id: 'readable', fileFormat: 'pdf', originalFilename: 'book.pdf' }),
    ])

    expect(selected?.id).toBe('readable')
  })

  it('按格式生成保存对话框过滤器', () => {
    expect(bookFileFilter('epub').extensions).toEqual(['epub'])
    expect(bookFileFilter('pdf').name).toBe('PDF 文档')
    expect(bookFileFilter('MD').extensions).toEqual(['md'])
    expect(bookFileFilter('txt')).toEqual({ name: '文本文件', extensions: ['txt'] })
  })
})
