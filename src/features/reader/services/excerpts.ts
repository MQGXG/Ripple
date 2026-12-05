import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { ExcerptListSchema, ExcerptSchema } from '@/services/ipc/schemas'
import type { Excerpt } from '@/types/app'

export async function listExcerpts(bookId?: string, limit?: number): Promise<Excerpt[]> {
  const raw = await invokeCommand<unknown>(Commands.excerptsList, {
    bookId: bookId ?? null,
    limit: limit ?? null,
  })

  return ExcerptListSchema.parse(raw)
}

export async function createExcerpt(
  bookId: string,
  locatorJson: string,
  content: string,
  note?: string | null,
): Promise<Excerpt> {
  const raw = await invokeCommand<unknown>(Commands.excerptsCreate, {
    input: { bookId, locatorJson, content, note: note ?? null },
  })

  return ExcerptSchema.parse(raw)
}

export async function updateExcerptNote(
  bookId: string,
  excerptId: string,
  note: string | null,
): Promise<Excerpt> {
  const raw = await invokeCommand<unknown>(Commands.excerptsUpdateNote, {
    input: { bookId, excerptId, note },
  })

  return ExcerptSchema.parse(raw)
}

export async function deleteExcerpt(bookId: string, excerptId: string): Promise<void> {
  await invokeCommand<void>(Commands.excerptsDelete, { bookId, excerptId })
}
