import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import {
  MemoDetailSchema,
  MemoListSchema,
} from '@/services/ipc/schemas'
import type { MemoDetail, MemoListPage } from '@/types/app'

export type MemoListStatus = 'active' | 'deleted'

export interface MemoListFilter {
  status?: MemoListStatus
  query?: string
  limit?: number
  offset?: number
}

export interface CreateMemoDraft {
  title?: string
  contentJson?: Record<string, unknown>
}

export interface UpdateMemoDraft {
  id: string
  baseRevision: number
  contentJson: Record<string, unknown>
}

export async function listMemos(filter: MemoListFilter = {}): Promise<MemoListPage> {
  const raw = await invokeCommand<unknown>(Commands.memosList, {
    input: {
      status: filter.status,
      query: filter.query,
      limit: filter.limit,
      offset: filter.offset,
    },
  })

  return MemoListSchema.parse(raw)
}

export async function getMemo(id: string): Promise<MemoDetail> {
  const raw = await invokeCommand<unknown>(Commands.memosGet, { id })
  return MemoDetailSchema.parse(raw)
}

export async function createMemo(draft: CreateMemoDraft = {}): Promise<MemoDetail> {
  const raw = await invokeCommand<unknown>(Commands.memosCreate, {
    input: {
      title: draft.title,
      contentJson: draft.contentJson,
    },
  })

  return MemoDetailSchema.parse(raw)
}

export async function updateMemo(draft: UpdateMemoDraft): Promise<MemoDetail> {
  const raw = await invokeCommand<unknown>(Commands.memosUpdate, {
    input: {
      id: draft.id,
      baseRevision: draft.baseRevision,
      contentJson: draft.contentJson,
    },
  })

  return MemoDetailSchema.parse(raw)
}

export async function renameMemo(id: string, title: string): Promise<MemoDetail> {
  const raw = await invokeCommand<unknown>(Commands.memosRename, {
    input: { id, title },
  })

  return MemoDetailSchema.parse(raw)
}

export async function deleteMemo(id: string): Promise<void> {
  await invokeCommand<void>(Commands.memosDelete, { id })
}

export async function restoreMemo(id: string): Promise<MemoDetail> {
  const raw = await invokeCommand<unknown>(Commands.memosRestore, { id })
  return MemoDetailSchema.parse(raw)
}

export async function purgeMemo(id: string): Promise<void> {
  await invokeCommand<void>(Commands.memosPurge, { id })
}
