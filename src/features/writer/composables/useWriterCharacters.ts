import { computed, ref } from 'vue'

import {
  createCharacterGroup,
  deleteCharacter,
  deleteCharacterGroup,
  listCharacterAppearanceOverview,
  listCharacterGroups,
  listCharacters,
  purgeCharacter,
  renameCharacterGroup,
  reorderCharacterGroups,
  reorderCharacters,
  restoreCharacter,
} from '@/features/writer/services/characters'
import { toIpcError, type IpcError } from '@/services/ipc/invoke'
import type {
  CharacterAppearanceOverview,
  CharacterDetail,
  CharacterGroup,
  CharacterSummary,
} from '@/types/app'

export interface CharacterSection {
  id: string | null
  name: string
  characters: CharacterSummary[]
}

/** 角色面板状态：列表、分组、回收站与本地同步。 */
export function useWriterCharacters(workId: string) {
  const groups = ref<CharacterGroup[]>([])
  const characters = ref<CharacterSummary[]>([])
  const deleted = ref<CharacterSummary[]>([])
  /** 出场统计（按角色 ID 索引）。仅包含已有命中记录的角色，未命中视为 0 次。 */
  const appearances = ref<Record<string, CharacterAppearanceOverview>>({})
  const query = ref('')
  const showTrash = ref(false)
  const loading = ref(false)
  const error = ref<IpcError | null>(null)

  let requestId = 0

  const sections = computed<CharacterSection[]>(() => {
    const keyword = query.value.trim().toLowerCase()
    const matches = (character: CharacterSummary) =>
      !keyword ||
      character.name.toLowerCase().includes(keyword) ||
      character.tagline.toLowerCase().includes(keyword) ||
      character.aliases.some((alias) => alias.name.toLowerCase().includes(keyword)) ||
      character.introPreview.toLowerCase().includes(keyword)

    const visible = characters.value.filter(matches)
    const ungrouped = visible.filter((character) => !character.groupId)
    const result: CharacterSection[] = []

    if (ungrouped.length > 0 || groups.value.length === 0) {
      result.push({ id: null, name: '未分组', characters: ungrouped })
    }

    for (const group of groups.value) {
      result.push({
        id: group.id,
        name: group.name,
        characters: visible.filter((character) => character.groupId === group.id),
      })
    }

    return keyword ? result.filter((section) => section.characters.length > 0) : result
  })

  async function load(): Promise<void> {
    const current = ++requestId
    loading.value = true
    error.value = null

    try {
      const [nextGroups, nextCharacters] = await Promise.all([
        listCharacterGroups(workId),
        listCharacters(workId, 'active'),
      ])

      if (current !== requestId) return

      groups.value = nextGroups
      characters.value = nextCharacters
    } catch (cause) {
      if (current !== requestId) return
      error.value = toIpcError(cause)
    } finally {
      if (current === requestId) loading.value = false
    }
  }

  async function loadTrash(): Promise<void> {
    loading.value = true
    error.value = null

    try {
      deleted.value = await listCharacters(workId, 'deleted')
    } catch (cause) {
      error.value = toIpcError(cause)
    } finally {
      loading.value = false
    }
  }

  /**
   * 读取整部作品的出场统计。
   * 统计只是列表辅助信息，失败时降级为空表，不覆盖角色列表错误提示。
   */
  async function loadAppearances(): Promise<void> {
    try {
      const items = await listCharacterAppearanceOverview(workId)
      appearances.value = Object.fromEntries(
        items.map((item) => [item.characterId, item]),
      )
    } catch {
      appearances.value = {}
    }
  }

  /** 单角色出场统计；没有扫描记录时按 0 次 / 0 章处理。 */
  function appearanceOf(characterId: string): CharacterAppearanceOverview {
    return (
      appearances.value[characterId] ?? {
        characterId,
        documentCount: 0,
        totalCount: 0,
      }
    )
  }

  async function setTrash(value: boolean): Promise<void> {
    showTrash.value = value
    if (value) {
      await loadTrash()
    } else {
      await load()
    }
  }

  async function reload(): Promise<void> {
    if (showTrash.value) await loadTrash()
    else await load()
  }

  function patch(detail: CharacterDetail): void {
    const summary = toSummary(detail)
    const index = characters.value.findIndex((character) => character.id === detail.id)

    if (index === -1) {
      characters.value.push(summary)
    } else {
      characters.value[index] = summary
    }

    characters.value.sort(
      (a, b) => a.sortOrder - b.sortOrder || a.createdAt.localeCompare(b.createdAt),
    )
  }

  function removeLocal(id: string): void {
    characters.value = characters.value.filter((character) => character.id !== id)
  }

  async function createGroup(name: string): Promise<void> {
    error.value = null

    try {
      await createCharacterGroup(workId, name)
      await load()
    } catch (cause) {
      error.value = toIpcError(cause)
      throw cause
    }
  }

  async function renameGroup(id: string, name: string): Promise<void> {
    error.value = null

    try {
      await renameCharacterGroup(id, name)
      await load()
    } catch (cause) {
      error.value = toIpcError(cause)
      throw cause
    }
  }

  async function removeGroup(id: string): Promise<void> {
    error.value = null

    try {
      await deleteCharacterGroup(id)
      await load()
    } catch (cause) {
      error.value = toIpcError(cause)
      throw cause
    }
  }

  async function moveGroupOrder(orderedIds: string[]): Promise<void> {
    error.value = null

    try {
      await reorderCharacterGroups(workId, orderedIds)
      await load()
    } catch (cause) {
      error.value = toIpcError(cause)
      throw cause
    }
  }

  async function moveCharacterOrder(
    groupId: string | null,
    orderedIds: string[],
  ): Promise<void> {
    error.value = null

    try {
      await reorderCharacters(workId, groupId, orderedIds)
      await load()
    } catch (cause) {
      error.value = toIpcError(cause)
      throw cause
    }
  }

  async function remove(id: string): Promise<void> {
    error.value = null

    try {
      await deleteCharacter(id)
      removeLocal(id)
    } catch (cause) {
      error.value = toIpcError(cause)
      throw cause
    }
  }

  async function restore(id: string): Promise<void> {
    error.value = null

    try {
      await restoreCharacter(id)
      await reload()
    } catch (cause) {
      error.value = toIpcError(cause)
      throw cause
    }
  }

  async function purge(id: string): Promise<void> {
    error.value = null

    try {
      await purgeCharacter(id)
      await reload()
    } catch (cause) {
      error.value = toIpcError(cause)
      throw cause
    }
  }

  return {
    groups,
    characters,
    deleted,
    appearances,
    query,
    showTrash,
    loading,
    error,
    sections,
    load,
    loadTrash,
    loadAppearances,
    appearanceOf,
    setTrash,
    reload,
    patch,
    removeLocal,
    createGroup,
    renameGroup,
    removeGroup,
    moveGroupOrder,
    moveCharacterOrder,
    remove,
    restore,
    purge,
  }
}

function toSummary(character: CharacterDetail): CharacterSummary {
  return {
    id: character.id,
    workId: character.workId,
    groupId: character.groupId,
    name: character.name,
    tagline: character.tagline,
    aliases: character.aliases,
    introPreview: character.introText.slice(0, 120),
    profileDocumentId: character.profileDocumentId,
    color: character.color,
    sortOrder: character.sortOrder,
    revision: character.revision,
    createdAt: character.createdAt,
    updatedAt: character.updatedAt,
    deletedAt: character.deletedAt,
    tags: character.tags,
  }
}
