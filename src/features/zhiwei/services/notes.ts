import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { NoteListSchema, NoteSchema } from '@/services/ipc/schemas'
import type { Note } from '@/types/app'

export interface NoteFilters {
  tagId?: string
  query?: string
  limit?: number
}

export interface NoteDraft {
  title?: string | null
  content: string
  tags?: string[]
  citationExcerptIds?: string[]
}

export async function listNotes(filters: NoteFilters = {}): Promise<Note[]> {
  const raw = await invokeCommand<unknown>(Commands.notesList, {
    tagId: filters.tagId ?? null,
    query: filters.query ?? null,
    limit: filters.limit ?? null,
  })

  return NoteListSchema.parse(raw)
}

export async function createNote(draft: NoteDraft): Promise<Note> {
  const raw = await invokeCommand<unknown>(Commands.notesCreate, {
    input: {
      title: draft.title ?? null,
      content: draft.content,
      tags: draft.tags ?? [],
      citationExcerptIds: draft.citationExcerptIds ?? [],
    },
  })

  return NoteSchema.parse(raw)
}

export async function updateNote(id: string, draft: NoteDraft): Promise<Note> {
  const raw = await invokeCommand<unknown>(Commands.notesUpdate, {
    input: {
      id,
      title: draft.title ?? null,
      content: draft.content,
      tags: draft.tags ?? [],
      citationExcerptIds: draft.citationExcerptIds ?? [],
    },
  })

  return NoteSchema.parse(raw)
}

export async function deleteNote(id: string): Promise<void> {
  await invokeCommand<void>(Commands.notesDelete, { id })
}
