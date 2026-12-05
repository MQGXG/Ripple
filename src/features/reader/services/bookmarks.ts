import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { BookmarkListSchema, BookmarkSchema } from '@/services/ipc/schemas'
import type { Bookmark } from '@/types/app'

export async function listBookmarks(bookId: string): Promise<Bookmark[]> {
  const raw = await invokeCommand<unknown>(Commands.bookmarksList, { bookId })
  return BookmarkListSchema.parse(raw)
}

export async function createBookmark(
  bookId: string,
  locatorJson: string,
  label: string,
): Promise<Bookmark> {
  const raw = await invokeCommand<unknown>(Commands.bookmarksCreate, {
    input: { bookId, locatorJson, label },
  })

  return BookmarkSchema.parse(raw)
}

export async function deleteBookmark(bookId: string, bookmarkId: string): Promise<void> {
  await invokeCommand<void>(Commands.bookmarksDelete, { bookId, bookmarkId })
}
