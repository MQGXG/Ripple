import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import {
  BookGroupsSchema,
  BookGroupSchema,
} from '@/services/ipc/schemas'
import type { BookGroup, BookGroups } from '@/types/app'

export async function listBookGroups(): Promise<BookGroups> {
  const raw = await invokeCommand<unknown>(Commands.bookGroupsList)
  return BookGroupsSchema.parse(raw)
}

export async function createBookGroup(name: string): Promise<BookGroup> {
  const raw = await invokeCommand<unknown>(Commands.bookGroupsCreate, { name })
  return BookGroupSchema.parse(raw)
}

export async function renameBookGroup(id: string, name: string): Promise<BookGroup> {
  const raw = await invokeCommand<unknown>(Commands.bookGroupsRename, { id, name })
  return BookGroupSchema.parse(raw)
}

export async function deleteBookGroup(id: string): Promise<void> {
  await invokeCommand<void>(Commands.bookGroupsDelete, { id })
}

export async function assignBookGroup(
  bookId: string,
  groupId: string | null,
): Promise<void> {
  await invokeCommand<void>(Commands.booksAssignGroup, { bookId, groupId })
}
