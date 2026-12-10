import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { ForeshadowListSchema, ForeshadowSchema } from '@/services/ipc/schemas'
import type { Foreshadow, ForeshadowLocator, ForeshadowStatus } from '@/types/app'

export interface CreateForeshadowDraft {
  workId: string
  title: string
  description?: string
  status?: ForeshadowStatus
  plantedLocator?: ForeshadowLocator | null
  recoveredLocator?: ForeshadowLocator | null
}

export interface UpdateForeshadowDraft {
  id: string
  baseRevision: number
  title: string
  description?: string
  status: ForeshadowStatus
  plantedLocator?: ForeshadowLocator | null
  recoveredLocator?: ForeshadowLocator | null
}

export async function listForeshadows(
  workId: string,
  status?: ForeshadowStatus,
): Promise<Foreshadow[]> {
  const raw = await invokeCommand<unknown>(Commands.foreshadowsList, {
    input: { workId, status },
  })
  return ForeshadowListSchema.parse(raw)
}

export async function listDeletedForeshadows(workId: string): Promise<Foreshadow[]> {
  const raw = await invokeCommand<unknown>(Commands.foreshadowsListDeleted, { workId })
  return ForeshadowListSchema.parse(raw)
}

export async function createForeshadow(draft: CreateForeshadowDraft): Promise<Foreshadow> {
  const raw = await invokeCommand<unknown>(Commands.foreshadowsCreate, {
    input: {
      workId: draft.workId,
      title: draft.title,
      description: draft.description ?? '',
      status: draft.status ?? 'unplanted',
      plantedLocator: draft.plantedLocator ?? null,
      recoveredLocator: draft.recoveredLocator ?? null,
    },
  })
  return ForeshadowSchema.parse(raw)
}

export async function updateForeshadow(draft: UpdateForeshadowDraft): Promise<Foreshadow> {
  const raw = await invokeCommand<unknown>(Commands.foreshadowsUpdate, {
    input: {
      id: draft.id,
      baseRevision: draft.baseRevision,
      title: draft.title,
      description: draft.description ?? '',
      status: draft.status,
      plantedLocator: draft.plantedLocator ?? null,
      recoveredLocator: draft.recoveredLocator ?? null,
    },
  })
  return ForeshadowSchema.parse(raw)
}

export async function deleteForeshadow(id: string): Promise<void> {
  await invokeCommand<void>(Commands.foreshadowsDelete, { id })
}

export async function restoreForeshadow(id: string): Promise<Foreshadow> {
  const raw = await invokeCommand<unknown>(Commands.foreshadowsRestore, { id })
  return ForeshadowSchema.parse(raw)
}

export async function purgeForeshadow(id: string): Promise<void> {
  await invokeCommand<void>(Commands.foreshadowsPurge, { id })
}
