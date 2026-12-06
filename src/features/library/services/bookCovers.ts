import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { BookDetailSchema } from '@/services/ipc/schemas'
import type { BookDetail } from '@/types/app'

export async function setBookCover(bookId: string, path: string): Promise<BookDetail> {
  const raw = await invokeCommand<unknown>(Commands.booksSetCover, { id: bookId, path })
  return BookDetailSchema.parse(raw)
}

export async function clearBookCover(bookId: string): Promise<BookDetail> {
  const raw = await invokeCommand<unknown>(Commands.booksClearCover, { id: bookId })
  return BookDetailSchema.parse(raw)
}
