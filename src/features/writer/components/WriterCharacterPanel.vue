<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'

import ContextMenu from '@/components/ui/ContextMenu.vue'
import TextPromptDialog from '@/components/ui/TextPromptDialog.vue'
import { useContextMenu, type ContextMenuItem } from '@/components/ui/useContextMenu'
import WriterCharacterAppearancesDialog from '@/features/writer/components/WriterCharacterAppearancesDialog.vue'
import WriterCharacterDetailDialog from '@/features/writer/components/WriterCharacterDetailDialog.vue'
import WriterCharacterDialog, {
  type CharacterFormValue,
} from '@/features/writer/components/WriterCharacterDialog.vue'
import WriterCharacterRelationsDialog from '@/features/writer/components/WriterCharacterRelationsDialog.vue'
import {
  useWriterCharacters,
  type CharacterSection,
} from '@/features/writer/composables/useWriterCharacters'
import { createCharacter, getCharacter, updateCharacter } from '@/features/writer/services/characters'
import { toIpcError } from '@/services/ipc/invoke'
import type { CharacterDetail, CharacterGroup, CharacterSummary } from '@/types/app'

const props = defineProps<{
  workId: string
}>()

const emit = defineEmits<{
  changed: []
  openProfileDocument: [documentId: string]
  openDocument: [documentId: string]
}>()

const {
  groups,
  deleted,
  characters,
  query,
  showTrash,
  loading,
  error,
  sections,
  load,
  loadAppearances,
  appearanceOf,
  setTrash,
  patch,
  remove,
  restore,
  purge,
  createGroup,
  renameGroup,
  removeGroup,
  moveGroupOrder,
  moveCharacterOrder,
} = useWriterCharacters(props.workId)

const menuOpen = ref(false)
const dialogOpen = ref(false)
const editingCharacter = ref<CharacterDetail | null>(null)
/** 只读详情：单击角色卡片进入，编辑走详情里的「编辑」按钮。 */
const detailOpen = ref(false)
const detailCharacter = ref<CharacterDetail | null>(null)
const detailLoading = ref(false)
const detailError = ref<string | null>(null)
/** 从只读详情进入编辑时，保存后回到详情而不是列表。 */
const returnToDetailAfterSave = ref(false)
const defaultGroupId = ref<string | null>(null)
const saving = ref(false)
const formError = ref<string | null>(null)
const activeCharacterId = ref<string | null>(null)
const appearanceCharacter = ref<CharacterSummary | null>(null)
const relationsTarget = ref<string | null>(null)
const cardMenu = useContextMenu()
const menuCharacter = ref<CharacterSummary | null>(null)

interface GroupDialogState {
  mode: 'create' | 'rename'
  group: CharacterGroup | null
}

const groupDialog = ref<GroupDialogState | null>(null)
const draggingId = ref<string | null>(null)
const overId = ref<string | null>(null)
const draggingGroupId = ref<string | null>(null)
const overGroupId = ref<string | null>(null)
const reorderEnabled = computed(() => query.value.trim().length === 0)

const groupDialogTitle = computed(() =>
  groupDialog.value?.mode === 'rename' ? '重命名分组' : '新建分组',
)
const groupDialogInitial = computed(() => groupDialog.value?.group?.name ?? '')

onMounted(() => {
  void load()
  // 出场统计与角色列表并行加载；统计失败不影响列表展示。
  void loadAppearances()
})

async function openCreate(groupId: string | null = null) {
  menuOpen.value = false
  formError.value = null
  editingCharacter.value = null
  defaultGroupId.value = groupId
  activeCharacterId.value = null
  returnToDetailAfterSave.value = false
  dialogOpen.value = true
}

async function deleteEditing() {
  const target = editingCharacter.value
  if (!target) return

  await run(() => remove(target.id))
  emit('changed')
  dialogOpen.value = false
  editingCharacter.value = null
  activeCharacterId.value = null
  returnToDetailAfterSave.value = false
}

function openAppearancesFromDialog(character: CharacterDetail) {
  appearanceCharacter.value = character
}

function openRelationsFromDialog(characterId: string) {
  relationsTarget.value = characterId
}

async function openEdit(id: string) {
  menuOpen.value = false
  formError.value = null
  // 右键菜单直接编辑，保存后回到列表。
  returnToDetailAfterSave.value = false

  try {
    const detail = await getCharacter(id)
    editingCharacter.value = detail
    defaultGroupId.value = detail.groupId
    activeCharacterId.value = detail.id
    dialogOpen.value = true
  } catch (cause) {
    error.value = toIpcError(cause)
  }
}

function closeDialog() {
  if (saving.value) return
  dialogOpen.value = false
  editingCharacter.value = null
  activeCharacterId.value = null
  returnToDetailAfterSave.value = false
}

/**
 * 单击角色卡片只打开只读详情，不直接进入编辑。
 * 详情加载失败时保留弹窗并显示错误，避免静默无响应。
 */
async function openDetail(id: string) {
  menuOpen.value = false
  detailOpen.value = true
  detailLoading.value = true
  detailError.value = null
  detailCharacter.value = null
  activeCharacterId.value = id

  try {
    detailCharacter.value = await getCharacter(id)
  } catch (cause) {
    detailError.value = toIpcError(cause).message
  } finally {
    detailLoading.value = false
  }
}

function closeDetail() {
  detailOpen.value = false
  detailCharacter.value = null
  detailError.value = null
  activeCharacterId.value = null
}

/** 详情里的「编辑」：复用已加载的详情，直接切到编辑表单，避免二次请求。 */
function editFromDetail() {
  const detail = detailCharacter.value
  if (!detail) return

  detailOpen.value = false
  detailCharacter.value = null
  detailError.value = null
  formError.value = null
  returnToDetailAfterSave.value = true
  editingCharacter.value = detail
  defaultGroupId.value = detail.groupId
  activeCharacterId.value = detail.id
  dialogOpen.value = true
}

function openProfileDocumentFromDetail(documentId: string) {
  closeDetail()
  emit('openProfileDocument', documentId)
}

function openAppearancesFromDetail() {
  const detail = detailCharacter.value
  if (!detail) return

  detailOpen.value = false
  detailCharacter.value = null
  detailError.value = null
  appearanceCharacter.value = detail
}

function openRelationsFromDetail() {
  const characterId = detailCharacter.value?.id
  if (!characterId) return

  detailOpen.value = false
  detailCharacter.value = null
  detailError.value = null
  openRelations(characterId)
}

function closeGroupDialog() {
  groupDialog.value = null
}

async function submitCharacter(value: CharacterFormValue) {
  saving.value = true
  formError.value = null

  try {
    const detail = editingCharacter.value
      ? await updateCharacter({
          id: editingCharacter.value.id,
          baseRevision: editingCharacter.value.revision,
          groupId: value.groupId,
          name: value.name,
          tagline: value.tagline,
          aliases: value.aliases,
          introJson: value.introJson,
          attributes: value.attributes,
          profileDocumentId: value.profileDocumentId,
          color: value.color,
          tags: value.tags,
        })
      : await createCharacter({
          workId: props.workId,
          groupId: value.groupId,
          name: value.name,
          tagline: value.tagline,
          aliases: value.aliases,
          introJson: value.introJson,
          attributes: value.attributes,
          profileDocumentId: value.profileDocumentId,
          color: value.color,
          tags: value.tags,
        })

    patch(detail)
    dialogOpen.value = false
    editingCharacter.value = null
    activeCharacterId.value = null

    // 从只读详情进入的编辑，保存后回到详情，保持查看上下文。
    if (returnToDetailAfterSave.value) {
      returnToDetailAfterSave.value = false
      detailOpen.value = true
      detailCharacter.value = detail
      activeCharacterId.value = detail.id
    }

    emit('changed')
  } catch (cause) {
    formError.value = toIpcError(cause).message
  } finally {
    saving.value = false
  }
}

async function confirmRemove(character: CharacterSummary) {
  if (!window.confirm(`将「${character.name}」移入回收站？`)) return
  await run(() => remove(character.id))
  emit('changed')
}

async function confirmPurge(character: CharacterSummary) {
  if (!window.confirm(`彻底删除「${character.name}」？此操作不可恢复。`)) return
  await run(() => purge(character.id))
  emit('changed')
}

function openAppearances(character: CharacterSummary) {
  menuOpen.value = false
  appearanceCharacter.value = character
}

function openRelations(characterId: string | null = null) {
  menuOpen.value = false
  relationsTarget.value = characterId
}

/** 角色卡片右键菜单：只展示当前可用的角色动作，未绑定设定大纲时不出「打开大纲」。 */
function openCharacterMenu(event: MouseEvent, character: CharacterSummary) {
  menuCharacter.value = character

  const items: ContextMenuItem[] = [{ id: 'edit', label: '编辑角色' }]

  if (character.profileDocumentId) {
    items.push({ id: 'open-profile', label: '打开角色设定大纲' })
  }

  items.push(
    { id: 'appearances', label: '出场记录' },
    { id: 'delete', label: '删除角色', danger: true },
  )

  cardMenu.openAt(event, items)
}

async function onCharacterMenuSelect(id: string) {
  const character = menuCharacter.value
  if (!character) return

  if (id === 'edit') {
    await openEdit(character.id)
    return
  }

  if (id === 'open-profile') {
    if (character.profileDocumentId) emit('openProfileDocument', character.profileDocumentId)
    return
  }

  if (id === 'appearances') {
    openAppearances(character)
    return
  }

  if (id === 'delete') await confirmRemove(character)
}

function openProfileDocumentFromDialog(documentId: string) {
  dialogOpen.value = false
  editingCharacter.value = null
  emit('openProfileDocument', documentId)
}

/** 出场记录里点击章节：先关掉弹窗，再交给页面统一做保存校验后打开。 */
function openDocumentFromAppearances(documentId: string) {
  appearanceCharacter.value = null
  emit('openDocument', documentId)
}

async function submitGroup(name: string) {
  const dialog = groupDialog.value
  groupDialog.value = null
  if (!dialog) return

  await run(() =>
    dialog.mode === 'create'
      ? createGroup(name)
      : renameGroup(dialog.group?.id ?? '', name),
  )
}

async function confirmRemoveGroup(group: CharacterGroup) {
  if (!window.confirm(`解散分组「${group.name}」？组内角色会移到未分组。`)) return
  await run(() => removeGroup(group.id))
}

function promptCreateGroup() {
  menuOpen.value = false
  groupDialog.value = { mode: 'create', group: null }
}

function promptRenameGroup(group: CharacterGroup) {
  groupDialog.value = { mode: 'rename', group }
}

async function toggleTrash() {
  menuOpen.value = false
  await run(() => setTrash(!showTrash.value))
}

async function restoreCharacter(character: CharacterSummary) {
  await run(() => restore(character.id))
  emit('changed')
}

async function run(action: () => Promise<unknown>) {
  try {
    await action()
  } catch (cause) {
    error.value = toIpcError(cause)
  }
}

function groupName(groupId: string | null): string {
  if (!groupId) return '未分组'
  return groups.value.find((group) => group.id === groupId)?.name ?? '未分组'
}

function onDragStart(event: DragEvent, character: CharacterSummary) {
  draggingId.value = character.id
  event.dataTransfer?.setData('text/plain', character.id)
  if (event.dataTransfer) event.dataTransfer.effectAllowed = 'move'
}

function onDragOver(event: DragEvent, character: CharacterSummary) {
  if (!draggingId.value || draggingId.value === character.id) return
  const dragging = sections.value
    .flatMap((section) => section.characters)
    .find((item) => item.id === draggingId.value)

  if (!dragging || dragging.groupId !== character.groupId) return
  event.preventDefault()
  overId.value = character.id
}

function onDragLeave(character: CharacterSummary) {
  if (overId.value === character.id) overId.value = null
}

async function onDrop(event: DragEvent, section: CharacterSection) {
  event.preventDefault()
  const fromId = draggingId.value
  const targetId = overId.value
  draggingId.value = null
  overId.value = null

  if (!fromId || !targetId || fromId === targetId) return

  const orderedIds = section.characters.map((character) => character.id)
  const fromIndex = orderedIds.indexOf(fromId)
  const targetIndex = orderedIds.indexOf(targetId)
  if (fromIndex < 0 || targetIndex < 0) return

  orderedIds.splice(targetIndex, 0, orderedIds.splice(fromIndex, 1)[0])
  await run(() => moveCharacterOrder(section.id, orderedIds))
}

function onDragEnd() {
  draggingId.value = null
  overId.value = null
}

function onGroupDragStart(event: DragEvent, section: CharacterSection) {
  if (!section.id || !reorderEnabled.value) return
  draggingGroupId.value = section.id
  event.dataTransfer?.setData('text/plain', section.id)
  if (event.dataTransfer) event.dataTransfer.effectAllowed = 'move'
}

function onGroupDragOver(event: DragEvent, section: CharacterSection) {
  if (!draggingGroupId.value || !section.id || draggingGroupId.value === section.id) return
  event.preventDefault()
  overGroupId.value = section.id
}

function onGroupDragLeave(section: CharacterSection) {
  if (overGroupId.value === section.id) overGroupId.value = null
}

async function onGroupDrop(event: DragEvent) {
  event.preventDefault()
  const fromId = draggingGroupId.value
  const targetId = overGroupId.value
  draggingGroupId.value = null
  overGroupId.value = null

  if (!fromId || !targetId || fromId === targetId) return

  const orderedIds = groups.value.map((group) => group.id)
  const fromIndex = orderedIds.indexOf(fromId)
  const targetIndex = orderedIds.indexOf(targetId)
  if (fromIndex < 0 || targetIndex < 0) return

  orderedIds.splice(targetIndex, 0, orderedIds.splice(fromIndex, 1)[0])
  await run(() => moveGroupOrder(orderedIds))
}

function onGroupDragEnd() {
  draggingGroupId.value = null
  overGroupId.value = null
}

async function openCharacter(id: string) {
  if (showTrash.value) await run(() => setTrash(false))
  await openEdit(id)
}

defineExpose({ openCharacter })
</script>

<template>
  <div class="flex h-full min-h-0 flex-col">
    <div class="relative shrink-0 px-2 pb-2 pt-2">
      <div class="flex items-center gap-1">
        <input
          v-model="query"
          type="search"
          class="min-w-0 flex-1 rounded border border-line bg-canvas px-2 py-1 text-xs text-ink outline-none placeholder:text-ink/30 focus:border-accent"
          placeholder="搜索角色"
        />
        <button
          type="button"
          class="flex h-7 w-7 shrink-0 items-center justify-center rounded text-sm text-ink/45 transition hover:bg-surface-muted hover:text-ink"
          title="新建角色"
          aria-label="新建角色"
          @click="openCreate()"
        >
          ＋
        </button>
        <button
          type="button"
          class="flex h-7 w-7 shrink-0 items-center justify-center rounded text-sm text-ink/45 transition hover:bg-surface-muted hover:text-ink"
          title="更多"
          aria-label="更多"
          @click="menuOpen = !menuOpen"
        >
          ⋯
        </button>
      </div>

      <button
        v-if="menuOpen"
        type="button"
        class="fixed inset-0 z-20 cursor-default"
        aria-label="关闭菜单"
        @click="menuOpen = false"
      />
      <div
        v-if="menuOpen"
        class="absolute right-2 top-9 z-30 w-32 rounded-md border border-line bg-surface py-1 text-xs shadow-lg"
      >
        <button
          type="button"
          class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
          @click="promptCreateGroup"
        >
          新建分组
        </button>
        <button
          type="button"
          class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
          @click="openRelations()"
        >
          角色关系图
        </button>
        <button
          type="button"
          class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
          @click="toggleTrash"
        >
          {{ showTrash ? '返回角色' : '回收站' }}
        </button>
      </div>
    </div>

    <div
      v-if="error"
      class="mx-2 mb-2 shrink-0 rounded border border-danger/30 bg-danger-soft px-2 py-1.5 text-[11px] text-danger"
    >
      {{ error.message }}
    </div>

    <div class="min-h-0 flex-1 overflow-y-auto px-2 pb-3">
      <div v-if="loading" class="px-1 py-4 text-xs text-ink/40">正在加载角色…</div>

      <template v-else-if="showTrash">
        <div v-if="deleted.length === 0" class="px-1 py-4 text-xs text-ink/40">
          角色回收站为空。
        </div>
        <ul v-else class="space-y-1">
          <li
            v-for="character in deleted"
            :key="character.id"
            class="rounded-md border border-line bg-surface px-2.5 py-2"
          >
            <div class="truncate text-[13px] font-medium text-ink">{{ character.name }}</div>
            <div class="mt-0.5 text-[10px] text-ink/35">{{ groupName(character.groupId) }}</div>
            <div class="mt-1.5 flex gap-1">
              <button
                type="button"
                class="rounded px-2 py-0.5 text-xs text-accent transition hover:bg-surface-muted"
                @click="restoreCharacter(character)"
              >
                恢复
              </button>
              <button
                type="button"
                class="rounded px-2 py-0.5 text-xs text-danger transition hover:bg-danger-soft"
                @click="confirmPurge(character)"
              >
                彻底删除
              </button>
            </div>
          </li>
        </ul>
      </template>

      <template v-else>
        <div
          v-if="sections.length === 1 && sections[0].characters.length === 0"
          class="px-1 py-4 text-xs leading-relaxed text-ink/40"
        >
          {{ query.trim() ? '没有匹配的角色。' : '还没有角色，先从新建一个开始。' }}
        </div>

        <section v-for="section in sections" :key="section.id ?? 'ungrouped'" class="mb-3">
          <header
            class="group mb-1 flex items-center gap-1 rounded px-1"
            :class="[
              section.id && reorderEnabled ? 'cursor-grab active:cursor-grabbing' : '',
              draggingGroupId === section.id ? 'opacity-40' : '',
              overGroupId === section.id ? 'ring-1 ring-accent/60' : '',
            ]"
            :draggable="Boolean(section.id) && reorderEnabled"
            @dragstart="onGroupDragStart($event, section)"
            @dragover="onGroupDragOver($event, section)"
            @dragleave="onGroupDragLeave(section)"
            @drop="onGroupDrop"
            @dragend="onGroupDragEnd"
          >
            <span class="min-w-0 flex-1 truncate text-[11px] font-medium text-ink/45">
              {{ section.name }}
              <span class="text-ink/25">{{ section.characters.length }}</span>
            </span>
            <template v-if="section.id">
              <button
                type="button"
                class="rounded px-1 text-[11px] text-ink/35 opacity-0 transition hover:bg-surface-muted hover:text-ink group-hover:opacity-100"
                title="新建角色"
                @click="openCreate(section.id)"
              >
                ＋
              </button>
              <button
                type="button"
                class="rounded px-1 text-[11px] text-ink/35 opacity-0 transition hover:bg-surface-muted hover:text-ink group-hover:opacity-100"
                title="重命名分组"
                @click="promptRenameGroup(groups.find((group) => group.id === section.id)!)"
              >
                ✎
              </button>
              <button
                type="button"
                class="rounded px-1 text-[11px] text-danger/60 opacity-0 transition hover:bg-danger-soft hover:text-danger group-hover:opacity-100"
                title="解散分组"
                @click="confirmRemoveGroup(groups.find((group) => group.id === section.id)!)"
              >
                ×
              </button>
            </template>
          </header>

          <p v-if="section.characters.length === 0" class="px-1 py-1 text-[11px] text-ink/25">
            暂无角色
          </p>

          <ul v-else class="space-y-1">
            <li
              v-for="character in section.characters"
              :key="character.id"
              :draggable="reorderEnabled"
              class="group/card relative rounded-md border px-2.5 py-1.5 transition"
              :class="[
                activeCharacterId === character.id
                  ? 'border-accent/40 bg-surface-muted'
                  : 'border-transparent hover:border-line hover:bg-surface-muted',
                draggingId === character.id ? 'opacity-40' : '',
                overId === character.id ? 'ring-1 ring-accent/60' : '',
              ]"
              @contextmenu="openCharacterMenu($event, character)"
              @dragstart="onDragStart($event, character)"
              @dragover="onDragOver($event, character)"
              @dragleave="onDragLeave(character)"
              @drop="onDrop($event, section)"
              @dragend="onDragEnd"
            >
              <button
                type="button"
                class="block w-full text-left"
                @click="openDetail(character.id)"
              >
                <div class="flex items-center gap-1.5">
                  <span
                    class="h-2 w-2 shrink-0 rounded-full"
                    :style="{
                      backgroundColor: character.color || 'transparent',
                      border: character.color ? 'none' : '1px solid var(--ripple-border)',
                    }"
                  />
                  <span class="min-w-0 flex-1 truncate text-[13px] font-medium text-ink">
                    {{ character.name }}
                  </span>
                  <!-- 标签胶囊：最多显示两个，其余折叠为 +N，避免长标签挤压角色名 -->
                  <span
                    v-if="character.tags.length > 0"
                    class="flex shrink-0 items-center gap-1"
                  >
                    <span
                      v-for="tag in character.tags.slice(0, 2)"
                      :key="tag.id"
                      class="max-w-[72px] truncate rounded bg-surface-muted px-1 text-[9px] leading-4 text-ink/45"
                      :title="tag.name"
                    >
                      {{ tag.name }}
                    </span>
                    <span
                      v-if="character.tags.length > 2"
                      class="text-[9px] leading-4 text-ink/35"
                      :title="character.tags.map((tag) => tag.name).join('、')"
                    >
                      +{{ character.tags.length - 2 }}
                    </span>
                  </span>
                  <span
                    v-if="character.profileDocumentId"
                    class="shrink-0 rounded bg-surface-muted px-1 text-[9px] leading-4 text-ink/45"
                    title="已绑定角色设定大纲"
                  >
                    设定
                  </span>
                </div>
                <div
                  v-if="character.tagline"
                  class="mt-0.5 truncate text-[10px] text-ink/40"
                >
                  {{ character.tagline }}
                </div>
                <div
                  v-else-if="character.aliases.length > 0"
                  class="mt-0.5 truncate text-[10px] text-ink/40"
                >
                  {{ character.aliases.map((alias) => alias.name).join(' / ') }}
                </div>
                <div
                  v-else-if="character.introPreview"
                  class="mt-0.5 truncate text-[10px] text-ink/35"
                >
                  {{ character.introPreview }}
                </div>
                <!-- 出场统计随卡片一起进入详情；出场记录入口保留在右键菜单与详情内 -->
                <div class="mt-0.5 truncate text-[10px] text-ink/40">
                  出场 {{ appearanceOf(character.id).totalCount }} 次 · 涉及
                  {{ appearanceOf(character.id).documentCount }} 章
                </div>
              </button>
              <div class="absolute right-1 top-1 hidden items-center gap-0.5 rounded bg-surface/90 group-hover/card:flex">
                <button
                  type="button"
                  class="rounded px-1 text-[11px] text-ink/40 transition hover:bg-surface-muted hover:text-ink"
                  title="出场统计"
                  @click.stop="openAppearances(character)"
                >
                  出场
                </button>
                <button
                  type="button"
                  class="rounded px-1 text-[11px] text-ink/40 transition hover:bg-surface-muted hover:text-ink"
                  title="角色关系"
                  @click.stop="openRelations(character.id)"
                >
                  关系
                </button>
                <button
                  type="button"
                  class="rounded px-1 text-[11px] text-ink/40 transition hover:bg-surface-muted hover:text-ink"
                  title="删除角色"
                  @click.stop="confirmRemove(character)"
                >
                  ×
                </button>
              </div>
            </li>
          </ul>
        </section>
      </template>
    </div>

    <WriterCharacterDetailDialog
      :open="detailOpen"
      :work-id="workId"
      :character="detailCharacter"
      :groups="groups"
      :loading="detailLoading"
      :error="detailError"
      :appearance="detailCharacter ? appearanceOf(detailCharacter.id) : null"
      @close="closeDetail"
      @edit="editFromDetail"
      @open-profile-document="openProfileDocumentFromDetail"
      @open-appearances="openAppearancesFromDetail"
      @open-relations="openRelationsFromDetail"
    />

    <WriterCharacterDialog
      :open="dialogOpen"
      :work-id="workId"
      :groups="groups"
      :character="editingCharacter"
      :default-group-id="defaultGroupId"
      :saving="saving"
      :error="formError"
      @close="closeDialog"
      @save="submitCharacter"
      @delete="deleteEditing"
      @open-appearances="openAppearancesFromDialog"
      @open-relations="openRelationsFromDialog"
      @open-profile-document="openProfileDocumentFromDialog"
      @groups-changed="load"
    />

    <TextPromptDialog
      :open="groupDialog !== null"
      :title="groupDialogTitle"
      :initial-value="groupDialogInitial"
      :placeholder="groupDialogTitle"
      @confirm="submitGroup"
      @close="closeGroupDialog"
    />

    <WriterCharacterAppearancesDialog
      :open="appearanceCharacter !== null"
      :character="appearanceCharacter"
      @close="appearanceCharacter = null"
      @open-document="openDocumentFromAppearances"
      @refreshed="loadAppearances"
    />

    <WriterCharacterRelationsDialog
      :open="relationsTarget !== null"
      :work-id="workId"
      :characters="characters"
      :focus-character-id="relationsTarget"
      @close="relationsTarget = null"
    />

    <ContextMenu
      :open="cardMenu.open.value"
      :x="cardMenu.x.value"
      :y="cardMenu.y.value"
      :items="cardMenu.items.value"
      :width="168"
      @select="onCharacterMenuSelect"
      @close="cardMenu.close"
    />
  </div>
</template>
