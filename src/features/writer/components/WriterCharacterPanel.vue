<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'

import TextPromptDialog from '@/components/ui/TextPromptDialog.vue'
import WriterCharacterAppearancesDialog from '@/features/writer/components/WriterCharacterAppearancesDialog.vue'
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
const defaultGroupId = ref<string | null>(null)
const saving = ref(false)
const formError = ref<string | null>(null)
const activeCharacterId = ref<string | null>(null)
const appearanceCharacter = ref<CharacterSummary | null>(null)
const relationsTarget = ref<string | null>(null)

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
})

async function openCreate(groupId: string | null = null) {
  menuOpen.value = false
  formError.value = null
  editingCharacter.value = null
  defaultGroupId.value = groupId
  activeCharacterId.value = null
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
              @dragstart="onDragStart($event, character)"
              @dragover="onDragOver($event, character)"
              @dragleave="onDragLeave(character)"
              @drop="onDrop($event, section)"
              @dragend="onDragEnd"
            >
              <button
                type="button"
                class="block w-full text-left"
                @click="openEdit(character.id)"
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
    />

    <WriterCharacterRelationsDialog
      :open="relationsTarget !== null"
      :work-id="workId"
      :characters="characters"
      :focus-character-id="relationsTarget"
      @close="relationsTarget = null"
    />
  </div>
</template>
