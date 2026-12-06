import { save } from '@tauri-apps/plugin-dialog'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { ExcerptExportResultSchema, ExcerptListSchema, ExcerptSchema } from '@/services/ipc/schemas'
import type { Excerpt, ExcerptExportResult } from '@/types/app'

export interface ExcerptFilters {
  bookId?: string
  tagId?: string
  query?: string
  limit?: number
}

export interface ExcerptRef {
  bookId: string
  excerptId: string
}

export type ExcerptExportFormat = 'markdown' | 'json'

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

export async function deleteExcerptsMany(items: ExcerptRef[]): Promise<number> {
  const count = await invokeCommand<number>(Commands.excerptsDeleteMany, { input: { items } })

  return count
}

export async function addTagsMany(items: ExcerptRef[], tags: string[]): Promise<number> {
  const count = await invokeCommand<number>(Commands.excerptsAddTagsMany, {
    input: { items, tags },
  })

  return count
}

export async function exportExcerpts(
  filters: ExcerptFilters,
  format: ExcerptExportFormat,
): Promise<ExcerptExportResult | null> {
  const extension = format === 'markdown' ? 'md' : 'json'
  const date = new Date().toISOString().slice(0, 10)
  const path = await save({
    defaultPath: `观澜摘录-${date}.${extension}`,
    filters: [
      {
        name: format === 'markdown' ? 'Markdown' : 'JSON',
        extensions: [extension],
      },
    ],
  })

  if (!path) return null

  const raw = await invokeCommand<unknown>(Commands.excerptsExport, {
    input: {
      format,
      bookId: filters.bookId ?? null,
      tagId: filters.tagId ?? null,
      query: filters.query ?? null,
      path,
    },
  })

  return ExcerptExportResultSchema.parse(raw)
}
