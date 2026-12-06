import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { ReaderNoteListSchema, ReaderNoteSchema } from '@/services/ipc/schemas'
import type { ReaderNote } from '@/types/app'

export interface CreateReaderNoteInput {
  bookId: string
  locatorJson: string
  quote: string
  content: string
}

export async function listReaderNotes(bookId: string): Promise<ReaderNote[]> {
  const raw = await invokeCommand<unknown>(Commands.readerNotesList, { bookId })

  return ReaderNoteListSchema.parse(raw)
}

export async function createReaderNote(input: CreateReaderNoteInput): Promise<ReaderNote> {
  const raw = await invokeCommand<unknown>(Commands.readerNotesCreate, { input })

  return ReaderNoteSchema.parse(raw)
}

export async function updateReaderNote(id: string, content: string): Promise<ReaderNote> {
  const raw = await invokeCommand<unknown>(Commands.readerNotesUpdate, {
    input: { id, content },
  })

  return ReaderNoteSchema.parse(raw)
}

export async function deleteReaderNote(id: string): Promise<void> {
  await invokeCommand<void>(Commands.readerNotesDelete, { id })
}
