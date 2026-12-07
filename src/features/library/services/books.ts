import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import {
  BookChapterListSchema,
  BookDetailSchema,
  BookFileListSchema,
  BookSummaryListSchema,
} from '@/services/ipc/schemas'
import type { BookChapter, BookDetail, BookFile, BookSummary } from '@/types/app'

export interface BookUpdateInput {
  id: string
  title: string
  subtitle: string | null
  authors: string[]
  publisher: string | null
  publishedAt: string | null
  language: string | null
  description: string | null
  coverPath: string | null
  isFavorite: boolean
}

export async function listBooks(): Promise<BookSummary[]> {
  const raw = await invokeCommand<unknown>(Commands.booksList)
  return BookSummaryListSchema.parse(raw)
}

export async function getBookDetail(id: string): Promise<BookDetail> {
  const raw = await invokeCommand<unknown>(Commands.booksGet, { id })
  return BookDetailSchema.parse(raw)
}

export async function getBookFiles(id: string): Promise<BookFile[]> {
  const raw = await invokeCommand<unknown>(Commands.booksGetFiles, { id })
  return BookFileListSchema.parse(raw)
}

export async function getBookChapters(id: string): Promise<BookChapter[]> {
  const raw = await invokeCommand<unknown>(Commands.booksGetChapters, { id })
  return BookChapterListSchema.parse(raw)
}

export async function updateBook(input: BookUpdateInput): Promise<BookDetail> {
  const raw = await invokeCommand<unknown>(Commands.booksUpdate, { input })
  return BookDetailSchema.parse(raw)
}

export async function deleteBook(id: string): Promise<void> {
  await invokeCommand<void>(Commands.booksDelete, { id })
}
