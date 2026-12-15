<script lang="ts">
/** 统一回收站覆盖的实体类型；页面与浮层共用。 */
export type TrashScope = 'chapter' | 'outline' | 'character' | 'foreshadow'
</script>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'

import {
  listCharacterGroups,
  listCharacters,
  purgeCharacter,
  restoreCharacter,
} from '@/features/writer/services/characters'
import {
  listDocuments,
  purgeDocument,
  restoreDocument,
} from '@/features/writer/services/documents'
import {
  listDeletedForeshadows,
  purgeForeshadow,
  restoreForeshadow,
} from '@/features/writer/services/foreshadows'
import { toIpcError } from '@/services/ipc/invoke'
import type {
  CharacterGroup,
  CharacterSummary,
  DocumentSummary,
  Foreshadow,
  ForeshadowStatus,
} from '@/types/app'

const props = defineProps<{
  open: boolean
  workId: string
  initialScope?: TrashScope
}>()

const emit = defineEmits<{
  close: []
  /** 恢复或彻底删除后通知外层刷新章节、大纲与角色。 */
  changed: [scope: TrashScope]
}>()

const TABS: Array<{ value: TrashScope; label: string }> = [
  { value: 'chapter', label: '章节' },
  { value: 'outline', label: '大纲' },
  { value: 'character', label: '角色' },
  { value: 'foreshadow', label: '伏笔' },
]

const FORESHADOW_STATUS_LABELS: Record<ForeshadowStatus, string> = {
  unplanted: '待埋下',
  planted: '待回收',
  recovered: '已回收',
}

const scope = ref<TrashScope>('chapter')
const chapters = ref<DocumentSummary[]>([])
const outlines = ref<DocumentSummary[]>([])
const characters = ref<CharacterSummary[]>([])
const foreshadows = ref<Foreshadow[]>([])
const groups = ref<CharacterGroup[]>([])
const loading = ref(false)
const error = ref<string | null>(null)
const busyId = ref<string | null>(null)

const counts = computed<Record<TrashScope, number>>(() => ({
  chapter: chapters.value.length,
  outline: outlines.value.length,
  character: characters.value.length,
  foreshadow: foreshadows.value.length,
}))

const visibleItems = computed<Array<DocumentSummary | CharacterSummary | Foreshadow>>(() => {
  if (scope.value === 'chapter') return chapters.value
  if (scope.value === 'outline') return outlines.value
  if (scope.value === 'foreshadow') return foreshadows.value
  return characters.value
})

const groupNames = computed(
  () => new Map(groups.value.map((group) => [group.id, group.name])),
)

const emptyText = computed(() => `${TABS.find((tab) => tab.value === scope.value)?.label}回收站为空。`)

watch(
  () => props.open,
  (open) => {
    if (!open) return
    scope.value = props.initialScope ?? 'chapter'
    void load()
  },
  { immediate: true },
)

watch(
  () => props.initialScope,
  (next) => {
    if (props.open && next) scope.value = next
  },
)

watch(
  () => props.workId,
  () => {
    if (props.open) void load()
  },
)

function onKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape' && props.open) emit('close')
}

onMounted(() => document.addEventListener('keydown', onKeydown))
onBeforeUnmount(() => document.removeEventListener('keydown', onKeydown))

async function load() {
  if (!props.workId) return

  loading.value = true
  error.value = null

  try {
    const [nextChapters, nextOutlines, nextCharacters, nextForeshadows, nextGroups] =
      await Promise.all([
        listDocuments({ workId: props.workId, status: 'deleted', scope: 'chapter', limit: 500 }),
        listDocuments({ workId: props.workId, status: 'deleted', scope: 'outline', limit: 500 }),
        listCharacters(props.workId, 'deleted'),
        listDeletedForeshadows(props.workId),
        listCharacterGroups(props.workId),
      ])

    chapters.value = nextChapters
    outlines.value = nextOutlines
    characters.value = nextCharacters
    foreshadows.value = nextForeshadows
    groups.value = nextGroups
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

async function onRestore(item: DocumentSummary | CharacterSummary | Foreshadow) {
  if (busyId.value) return

  const targetScope = scope.value
  busyId.value = item.id
  error.value = null

  try {
    if (targetScope === 'character') {
      await restoreCharacter(item.id)
    } else if (targetScope === 'foreshadow') {
      await restoreForeshadow(item.id)
    } else {
      await restoreDocument(item.id)
    }
    await load()
    emit('changed', targetScope)
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    busyId.value = null
  }
}

async function onPurge(item: DocumentSummary | CharacterSummary | Foreshadow) {
  if (busyId.value) return

  const targetScope = scope.value
  const label = TABS.find((tab) => tab.value === targetScope)?.label ?? '内容'
  if (!window.confirm(`彻底删除${label}「${itemName(item)}」？此操作不可恢复。`)) return

  busyId.value = item.id
  error.value = null

  try {
    if (targetScope === 'character') {
      await purgeCharacter(item.id)
    } else if (targetScope === 'foreshadow') {
      await purgeForeshadow(item.id)
    } else {
      await purgeDocument(item.id)
    }
    await load()
    emit('changed', targetScope)
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    busyId.value = null
  }
}

function itemName(item: DocumentSummary | CharacterSummary | Foreshadow): string {
  return 'title' in item ? item.title : item.name
}

function itemMeta(item: DocumentSummary | CharacterSummary | Foreshadow): string {
  if ('status' in item) {
    return `${FORESHADOW_STATUS_LABELS[item.status]} · ${formatTime(item.deletedAt ?? item.updatedAt)}`
  }

  if ('title' in item) {
    return `${item.wordCount} 字 · ${formatTime(item.deletedAt ?? item.updatedAt)}`
  }

  const groupName = item.groupId ? groupNames.value.get(item.groupId) ?? '未分组' : '未分组'
  return `${groupName} · ${formatTime(item.deletedAt ?? item.updatedAt)}`
}

/** `2026-12-10T15:05:00Z` → `2026-12-10 15:05`；解析失败时原样返回。 */
function formatTime(value: string): string {
  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return value

  const pad = (part: number) => String(part).padStart(2, '0')
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())} ${pad(
    date.getHours(),
  )}:${pad(date.getMinutes())}`
}
</script>

<template>
  <div
    v-if="open"
    class="fixed inset-0 z-[60] flex items-center justify-center bg-canvas/70 px-4 py-6 backdrop-blur-sm"
    @click.self="emit('close')"
  >
    <section
      class="flex max-h-full w-full max-w-[860px] flex-col overflow-hidden rounded-xl border border-line bg-surface shadow-xl"
      role="dialog"
      aria-modal="true"
      aria-labelledby="writer-trash-title"
    >
      <header class="flex items-start justify-between border-b border-line px-5 py-3.5">
        <div class="min-w-0">
          <h2 id="writer-trash-title" class="text-sm font-medium text-ink">回收站</h2>
          <p class="mt-0.5 text-[11px] text-ink/40">当前作品的章节、大纲、角色与伏笔</p>
        </div>
        <button
          type="button"
          class="rounded px-2 py-1 text-base text-ink/45 transition hover:bg-surface-muted hover:text-ink"
          aria-label="关闭"
          @click="emit('close')"
        >
          ×
        </button>
      </header>

      <div class="flex shrink-0 gap-1 border-b border-line px-4 py-2">
        <button
          v-for="tab in TABS"
          :key="tab.value"
          type="button"
          class="rounded px-2.5 py-1 text-xs transition"
          :class="
            scope === tab.value
              ? 'bg-surface-muted font-medium text-ink'
              : 'text-ink/50 hover:bg-surface-muted hover:text-ink'
          "
          @click="scope = tab.value"
        >
          {{ tab.label }}
          <span class="text-ink/35">{{ counts[tab.value] }}</span>
        </button>
      </div>

      <div class="min-h-0 flex-1 overflow-y-auto px-4 py-3">
        <p
          v-if="error"
          class="mb-2 rounded border border-danger/30 bg-danger-soft px-2 py-1 text-[11px] text-danger"
        >
          {{ error }}
        </p>

        <div v-if="loading" class="py-10 text-center text-xs text-ink/35">正在加载…</div>

        <p v-else-if="visibleItems.length === 0" class="py-10 text-center text-xs text-ink/30">
          {{ emptyText }}
        </p>

        <ul v-else class="space-y-1.5">
          <li
            v-for="item in visibleItems"
            :key="item.id"
            class="flex items-start justify-between gap-3 rounded-lg border border-line bg-canvas px-3 py-2.5"
          >
            <div class="min-w-0">
              <div class="truncate text-[13px] font-medium text-ink">{{ itemName(item) }}</div>
              <div class="mt-0.5 text-[11px] text-ink/40">{{ itemMeta(item) }}</div>
            </div>
            <div class="flex shrink-0 gap-1">
              <button
                type="button"
                class="rounded px-2 py-0.5 text-xs text-accent transition hover:bg-surface-muted disabled:cursor-default disabled:opacity-50"
                :disabled="busyId === item.id"
                @click="onRestore(item)"
              >
                恢复
              </button>
              <button
                type="button"
                class="rounded px-2 py-0.5 text-xs text-danger transition hover:bg-danger-soft disabled:cursor-default disabled:opacity-50"
                :disabled="busyId === item.id"
                @click="onPurge(item)"
              >
                彻底删除
              </button>
            </div>
          </li>
        </ul>
      </div>

      <footer class="border-t border-line px-5 py-2.5 text-[11px] text-ink/40">
        恢复后回到原分类；彻底删除不可恢复。
      </footer>
    </section>
  </div>
</template>
