import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import {
  CharacterAppearanceListSchema,
  CharacterAppearanceOverviewListSchema,
  CharacterDetailSchema,
  CharacterGroupListSchema,
  CharacterGroupSchema,
  CharacterRelationListSchema,
  CharacterRelationSchema,
  CharacterSummaryListSchema,
} from '@/services/ipc/schemas'
import type {
  CharacterAlias,
  CharacterAppearance,
  CharacterAppearanceOverview,
  CharacterAttribute,
  CharacterDetail,
  CharacterGroup,
  CharacterRelation,
  CharacterSummary,
} from '@/types/app'

export type CharacterListStatus = 'active' | 'deleted'

export interface CreateCharacterDraft {
  workId: string
  groupId?: string | null
  name: string
  tagline?: string
  aliases?: CharacterAlias[]
  introJson?: Record<string, unknown>
  attributes?: CharacterAttribute[]
  profileDocumentId?: string | null
  color?: string
  tags?: string[]
}

export interface UpdateCharacterDraft {
  id: string
  baseRevision: number
  groupId?: string | null
  name: string
  tagline?: string
  aliases?: CharacterAlias[]
  introJson?: Record<string, unknown>
  attributes?: CharacterAttribute[]
  profileDocumentId?: string | null
  color?: string
  tags?: string[]
}

export async function listCharacterGroups(workId: string): Promise<CharacterGroup[]> {
  const raw = await invokeCommand<unknown>(Commands.characterGroupsList, { workId })
  return CharacterGroupListSchema.parse(raw)
}

export async function createCharacterGroup(workId: string, name: string): Promise<CharacterGroup> {
  const raw = await invokeCommand<unknown>(Commands.characterGroupsCreate, {
    input: { workId, name },
  })
  return CharacterGroupSchema.parse(raw)
}

export async function renameCharacterGroup(id: string, name: string): Promise<CharacterGroup> {
  const raw = await invokeCommand<unknown>(Commands.characterGroupsRename, {
    input: { id, name },
  })
  return CharacterGroupSchema.parse(raw)
}

export async function deleteCharacterGroup(id: string): Promise<void> {
  await invokeCommand<void>(Commands.characterGroupsDelete, { id })
}

export async function reorderCharacterGroups(workId: string, orderedIds: string[]): Promise<void> {
  await invokeCommand<void>(Commands.characterGroupsReorder, {
    input: { workId, orderedIds },
  })
}

export async function listCharacters(
  workId: string,
  status: CharacterListStatus = 'active',
): Promise<CharacterSummary[]> {
  const raw = await invokeCommand<unknown>(Commands.charactersList, {
    input: { workId, status },
  })
  return CharacterSummaryListSchema.parse(raw)
}

export async function getCharacter(id: string): Promise<CharacterDetail> {
  const raw = await invokeCommand<unknown>(Commands.charactersGet, { id })
  return CharacterDetailSchema.parse(raw)
}

export async function createCharacter(draft: CreateCharacterDraft): Promise<CharacterDetail> {
  const raw = await invokeCommand<unknown>(Commands.charactersCreate, {
    input: {
      workId: draft.workId,
      groupId: draft.groupId ?? null,
      name: draft.name,
      tagline: draft.tagline ?? '',
      aliases: draft.aliases ?? [],
      introJson: draft.introJson,
      attributes: draft.attributes ?? [],
      profileDocumentId: draft.profileDocumentId ?? null,
      color: draft.color ?? '',
      tags: draft.tags ?? [],
    },
  })
  return CharacterDetailSchema.parse(raw)
}

export async function updateCharacter(draft: UpdateCharacterDraft): Promise<CharacterDetail> {
  const raw = await invokeCommand<unknown>(Commands.charactersUpdate, {
    input: {
      id: draft.id,
      baseRevision: draft.baseRevision,
      groupId: draft.groupId ?? null,
      name: draft.name,
      tagline: draft.tagline ?? '',
      aliases: draft.aliases ?? [],
      introJson: draft.introJson,
      attributes: draft.attributes ?? [],
      profileDocumentId: draft.profileDocumentId ?? null,
      color: draft.color ?? '',
      tags: draft.tags ?? [],
    },
  })
  return CharacterDetailSchema.parse(raw)
}

export async function deleteCharacter(id: string): Promise<void> {
  await invokeCommand<void>(Commands.charactersDelete, { id })
}

export async function restoreCharacter(id: string): Promise<CharacterDetail> {
  const raw = await invokeCommand<unknown>(Commands.charactersRestore, { id })
  return CharacterDetailSchema.parse(raw)
}

export async function purgeCharacter(id: string): Promise<void> {
  await invokeCommand<void>(Commands.charactersPurge, { id })
}

export async function reorderCharacters(
  workId: string,
  groupId: string | null,
  orderedIds: string[],
): Promise<void> {
  await invokeCommand<void>(Commands.charactersReorder, {
    input: { workId, groupId, orderedIds },
  })
}

export async function scanCharacterAppearances(
  workId: string,
): Promise<CharacterAppearanceOverview[]> {
  const raw = await invokeCommand<unknown>(Commands.charactersScanAppearances, { workId })
  return CharacterAppearanceOverviewListSchema.parse(raw)
}

export async function listCharacterAppearanceOverview(
  workId: string,
): Promise<CharacterAppearanceOverview[]> {
  const raw = await invokeCommand<unknown>(Commands.charactersAppearancesOverview, { workId })
  return CharacterAppearanceOverviewListSchema.parse(raw)
}

export async function listCharacterAppearances(id: string): Promise<CharacterAppearance[]> {
  const raw = await invokeCommand<unknown>(Commands.charactersAppearances, { id })
  return CharacterAppearanceListSchema.parse(raw)
}

export interface CreateCharacterRelationDraft {
  workId: string
  fromCharacterId: string
  toCharacterId: string
  /** from 对 to 的称谓；与 toLabel 至少填写一个。 */
  fromLabel: string
  /** to 对 from 的称谓；可为空。 */
  toLabel?: string
  description?: string
}

export interface UpdateCharacterRelationDraft {
  id: string
  fromLabel: string
  toLabel?: string
  description?: string
}

export async function listCharacterRelations(workId: string): Promise<CharacterRelation[]> {
  const raw = await invokeCommand<unknown>(Commands.characterRelationsList, { workId })
  return CharacterRelationListSchema.parse(raw)
}

export async function createCharacterRelation(
  draft: CreateCharacterRelationDraft,
): Promise<CharacterRelation> {
  const raw = await invokeCommand<unknown>(Commands.characterRelationsCreate, {
    input: {
      workId: draft.workId,
      fromCharacterId: draft.fromCharacterId,
      toCharacterId: draft.toCharacterId,
      fromLabel: draft.fromLabel,
      toLabel: draft.toLabel ?? '',
      description: draft.description ?? '',
    },
  })
  return CharacterRelationSchema.parse(raw)
}

export async function updateCharacterRelation(
  draft: UpdateCharacterRelationDraft,
): Promise<CharacterRelation> {
  const raw = await invokeCommand<unknown>(Commands.characterRelationsUpdate, {
    input: {
      id: draft.id,
      fromLabel: draft.fromLabel,
      toLabel: draft.toLabel ?? '',
      description: draft.description ?? '',
    },
  })
  return CharacterRelationSchema.parse(raw)
}

export async function deleteCharacterRelation(id: string): Promise<void> {
  await invokeCommand<void>(Commands.characterRelationsDelete, { id })
}
