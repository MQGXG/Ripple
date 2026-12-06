import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { ExcerptListSchema, ExcerptSchema } from '@/services/ipc/schemas'
import type { Excerpt } from '@/types/app'

export interface ExcerptFilters {
  bookId?: string
  tagId?: string
  query?: string
  limit?: number
}

export async function listExcerpts(filters: ExcerptFilters = {}): Promise<Excerpt[]> {
  const raw = await invokeCommand<unknown>(Commands.excerptsList, {
    bookId: filters.bookId ?? null,
    tagId: filters.tagId ?? null,
    query: filters.query ?? null,
    limit: filters.limit ?? null,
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

export async function setExcerptTags(
  bookId: string,
  excerptId: string,
  tags: string[],
): Promise<Excerpt> {
  const raw = await invokeCommand<unknown>(Commands.excerptsSetTags, {
    input: { bookId, excerptId, tags },
  })

  return ExcerptSchema.parse(raw)
}

export async function deleteExcerpt(bookId: string, excerptId: string): Promise<void> {
  await invokeCommand<void>(Commands.excerptsDelete, { bookId, excerptId })
}
