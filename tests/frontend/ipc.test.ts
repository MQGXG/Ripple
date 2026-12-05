import { describe, expect, it } from 'vitest'
import { Commands } from '@/services/ipc/commands'
import { BookDetailSchema } from '@/services/ipc/schemas'

const validBook = {
  id: 'book-1',
  title: '观澜',
  subtitle: null,
  authors: ['张三'],
  publisher: null,
  publishedAt: null,
  language: 'zh',
  description: null,
  coverPath: null,
  format: 'epub',
  isFavorite: false,
  createdAt: '2026-01-01T00:00:00Z',
  updatedAt: '2026-01-01T00:00:00Z',
}

describe('IPC contracts', () => {
  it('registers the book CRUD command names', () => {
    expect(Commands.booksGet).toBe('books_get')
    expect(Commands.booksUpdate).toBe('books_update')
    expect(Commands.booksDelete).toBe('books_delete')
  })

  it('accepts a valid book detail payload', () => {
    expect(BookDetailSchema.parse(validBook)).toEqual(validBook)
  })

  it('rejects a book detail payload without authors', () => {
    const invalid = { ...validBook } as Record<string, unknown>
    delete invalid.authors
    expect(BookDetailSchema.safeParse(invalid).success).toBe(false)
  })
})
