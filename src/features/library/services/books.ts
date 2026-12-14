import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import {
  BookChapterListSchema,
  BookDetailSchema,
  BookFileExportSchema,
  BookFileListSchema,
  BookSummaryListSchema,
  TrashBookListSchema,
} from '@/services/ipc/schemas'
import type {
  BookChapter,
  BookDetail,
  BookFile,
  BookFileExport,
  BookSummary,
  TrashBook,
} from '@/types/app'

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

/** 把书籍托管的原文件复制到用户选择的位置，不做格式转换。 */
export async function exportBookFile(
  id: string,
  path: string,
): Promise<BookFileExport> {
  const raw = await invokeCommand<unknown>(Commands.booksExportFile, {
    input: { id, path },
  })
  return BookFileExportSchema.parse(raw)
}

const READABLE_BOOK_FORMATS = ['epub', 'pdf', 'txt', 'md']

/** 与阅读器一致：取第一个可读格式的文件。 */
export function readableBookFile(files: BookFile[]): BookFile | undefined {
  return files.find((file) =>
    READABLE_BOOK_FORMATS.includes(file.fileFormat.toLowerCase()),
  )
}

export function bookFileFilter(format: string): { name: string; extensions: string[] } {
  switch (format.toLowerCase()) {
    case 'epub':
      return { name: 'EPUB 电子书', extensions: ['epub'] }
    case 'pdf':
      return { name: 'PDF 文档', extensions: ['pdf'] }
    case 'md':
      return { name: 'Markdown', extensions: ['md'] }
    default:
      return { name: '文本文件', extensions: [format.toLowerCase() || 'txt'] }
  }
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

export async function listDeletedBooks(): Promise<TrashBook[]> {
  const raw = await invokeCommand<unknown>(Commands.booksListDeleted)
  return TrashBookListSchema.parse(raw)
}

export async function restoreBook(id: string): Promise<void> {
  await invokeCommand<void>(Commands.booksRestore, { id })
}

export async function purgeBook(id: string): Promise<void> {
  await invokeCommand<void>(Commands.booksPurge, { id })
}

export async function purgeAllDeletedBooks(): Promise<number> {
  const raw = await invokeCommand<unknown>(Commands.booksPurgeAll)
  return typeof raw === 'number' ? raw : Number(raw) || 0
}
