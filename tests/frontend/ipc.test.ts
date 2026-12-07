import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { describe, expect, it } from 'vitest'
import { Commands } from '@/services/ipc/commands'
import { toIpcError } from '@/services/ipc/invoke'
import {
  BookChapterListSchema,
  BookDetailSchema,
  BookGroupsSchema,
  BookImportResultSchema,
  BookSummarySchema,
} from '@/services/ipc/schemas'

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
  it('keeps frontend command names in sync with the tauri handler', () => {
    const source = readFileSync(
      resolve(process.cwd(), 'src-tauri/src/lib.rs'),
      'utf8',
    )
    const backend = [...source.matchAll(/commands::[a-z_]+::([a-z0-9_]+)/g)].map(
      (match) => match[1]!,
    )
    const frontend = Object.values(Commands)

    expect(new Set(backend).size).toBe(backend.length)
    expect(new Set(frontend).size).toBe(frontend.length)
    expect(new Set(frontend)).toEqual(new Set(backend))
  })

  it('registers the book CRUD command names', () => {
    expect(Commands.booksList).toBe('books_list')
    expect(Commands.booksImport).toBe('books_import')
    expect(Commands.booksGet).toBe('books_get')
    expect(Commands.booksGetChapters).toBe('books_get_chapters')
    expect(Commands.booksUpdate).toBe('books_update')
    expect(Commands.booksDelete).toBe('books_delete')
    expect(Commands.bookGroupsList).toBe('book_groups_list')
    expect(Commands.bookGroupsCreate).toBe('book_groups_create')
    expect(Commands.bookGroupsRename).toBe('book_groups_rename')
    expect(Commands.bookGroupsDelete).toBe('book_groups_delete')
    expect(Commands.booksAssignGroup).toBe('books_assign_group')
    expect(Commands.bookmarksCreate).toBe('bookmarks_create')
    expect(Commands.bookmarksList).toBe('bookmarks_list')
    expect(Commands.bookmarksDelete).toBe('bookmarks_delete')
    expect(Commands.highlightsCreate).toBe('highlights_create')
    expect(Commands.highlightsList).toBe('highlights_list')
    expect(Commands.highlightsUpdate).toBe('highlights_update')
    expect(Commands.highlightsDelete).toBe('highlights_delete')
    expect(Commands.annotationsCreate).toBe('annotations_create')
    expect(Commands.annotationsUpdate).toBe('annotations_update')
    expect(Commands.annotationsDelete).toBe('annotations_delete')
    expect(Commands.readerGetRecent).toBe('reader_get_recent')
  })

  it('normalizes Tauri error payloads for the UI', () => {
    expect(
      toIpcError({ code: 'BOOK_ALREADY_IMPORTED', message: '已在书库中', details: { id: 'b1' } }),
    ).toEqual({
      code: 'BOOK_ALREADY_IMPORTED',
      message: '已在书库中',
      details: { id: 'b1' },
    })

    expect(toIpcError('boom')).toEqual({ code: undefined, message: 'boom' })
  })

  it('accepts a valid book detail payload', () => {
    expect(BookDetailSchema.parse(validBook)).toEqual(validBook)
  })

  it('accepts a book import result with task id', () => {
    const payload = { taskId: 'task-1', book: validBook }
    expect(BookImportResultSchema.parse(payload)).toEqual(payload)
  })

  it('accepts a book summary with authors', () => {
    const summary = {
      id: 'book-1',
      title: '观澜',
      authors: ['张三', '李四'],
      format: 'epub',
      coverPath: null,
      groupId: null,
      createdAt: '2026-01-01T00:00:00Z',
      updatedAt: '2026-01-01T00:00:00Z',
      isFavorite: false,
      progressPercent: 0.25,
      lastReadAt: null,
      fileSize: 1024,
    }

    expect(BookSummarySchema.parse(summary)).toEqual(summary)
  })

  it('accepts book groups with counts', () => {
    const payload = {
      groups: [
        { id: 'group-1', name: '待读', sortOrder: 0, bookCount: 2 },
      ],
      ungroupedCount: 3,
    }

    expect(BookGroupsSchema.parse(payload)).toEqual(payload)
  })

  it('rejects a book detail payload without authors', () => {
    const invalid = { ...validBook } as Record<string, unknown>
    delete invalid.authors
    expect(BookDetailSchema.safeParse(invalid).success).toBe(false)
  })

  it('accepts chapter lists with nullable parent and href', () => {
    const chapters = [
      { id: 'ch-1', bookId: 'book-1', parentId: null, title: '第一章', href: null, orderIndex: 0 },
      {
        id: 'ch-2',
        bookId: 'book-1',
        parentId: 'ch-1',
        title: '第一节',
        href: 'Text/ch-2.xhtml',
        orderIndex: 1,
      },
    ]

    expect(BookChapterListSchema.parse(chapters)).toEqual(chapters)
  })
})
