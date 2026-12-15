<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'

import WriterNavIcon from '@/features/writer/components/WriterNavIcon.vue'
import WriterForeshadowDialog, {
  type ForeshadowFormValue,
} from '@/features/writer/components/WriterForeshadowDialog.vue'
import {
  useWriterForeshadows,
  type ForeshadowFilter,
} from '@/features/writer/composables/useWriterForeshadows'
import { toIpcError } from '@/services/ipc/invoke'
import type { Foreshadow, ForeshadowLocator, ForeshadowStatus } from '@/types/app'

const props = defineProps<{
  workId: string
  /** 读取编辑器当前选区；未打开章节时返回 null。 */
  captureLocator?: () => ForeshadowLocator | null
}>()

const emit = defineEmits<{
  openTrash: []
  locate: [locator: ForeshadowLocator]
  changed: []
}>()

const {
  items,
  filter,
  query,
  loading,
  error,
  counts,
  visibleItems,
  load,
  create,
  update,
  remove,
} = useWriterForeshadows(props.workId)

const FILTERS: Array<{ value: ForeshadowFilter; label: string }> = [
  { value: 'all', label: '全部' },
  { value: 'unplanted', label: '待埋下' },
  { value: 'planted', label: '待回收' },
  { value: 'recovered', label: '已回收' },
]

const STATUS_LABELS: Record<ForeshadowStatus, string> = {
  unplanted: '待埋下',
  planted: '待回收',
  recovered: '已回收',
}

const dialogOpen = ref(false)
const editing = ref<Foreshadow | null>(null)
const presetStatus = ref<ForeshadowStatus | null>(null)
const presetPlanted = ref<ForeshadowLocator | null>(null)
const saving = ref(false)
const formError = ref<string | null>(null)

onMounted(() => {
  void load()
})

watch(
  () => props.workId,
  () => {
    filter.value = 'all'
    query.value = ''
    void load()
  },
)

function statusLabel(status: ForeshadowStatus): string {
  return STATUS_LABELS[status]
}

function statusClass(status: ForeshadowStatus): string {
  if (status === 'planted') return 'bg-accent/10 text-accent'
  if (status === 'recovered') return 'bg-surface-muted text-ink/40'
  return 'bg-surface-muted text-ink/50'
}

/** 新建入口：正文右键带入埋下位置时，状态预设为「待回收」。 */
function openCreate(planted: ForeshadowLocator | null = null) {
  editing.value = null
  presetStatus.value = planted ? 'planted' : 'unplanted'
  presetPlanted.value = planted
  formError.value = null
  dialogOpen.value = true
}

function openEdit(item: Foreshadow, status: ForeshadowStatus | null = null) {
  editing.value = item
  presetStatus.value = status
  presetPlanted.value = null
  formError.value = null
  dialogOpen.value = true
}

function closeDialog() {
  if (saving.value) return
  dialogOpen.value = false
  editing.value = null
  formError.value = null
}

async function submit(value: ForeshadowFormValue) {
  saving.value = true
  formError.value = null

  try {
    if (editing.value) {
      await update({
        id: editing.value.id,
        baseRevision: editing.value.revision,
        title: value.title,
        description: value.description,
        status: value.status,
        plantedLocator: value.plantedLocator,
        recoveredLocator: value.recoveredLocator,
      })
    } else {
      await create(value)
    }

    dialogOpen.value = false
    editing.value = null
    emit('changed')
  } catch (cause) {
    formError.value = toIpcError(cause).message
  } finally {
    saving.value = false
  }
}

async function confirmRemove(item: Foreshadow) {
  if (!window.confirm(`将伏笔「${item.title}」移入回收站？`)) return

  try {
    await remove(item.id)
    emit('changed')
  } catch (cause) {
    error.value = toIpcError(cause)
  }
}

function locate(locator: ForeshadowLocator) {
  emit('locate', locator)
}

function onDialogLocate(locator: ForeshadowLocator) {
  dialogOpen.value = false
  editing.value = null
  emit('locate', locator)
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

defineExpose({ openCreate, reload: load })
</script>

<template>
  <div class="flex h-full min-h-0 flex-col">
    <div class="shrink-0 px-2 pb-2 pt-2">
      <div class="flex items-center gap-1">
        <input
          v-model="query"
          type="search"
          class="min-w-0 flex-1 rounded border border-line bg-canvas px-2 py-1 text-xs text-ink outline-none placeholder:text-ink/30 focus:border-accent"
          placeholder="搜索伏笔"
        />
        <button
          type="button"
          class="flex h-7 w-7 shrink-0 items-center justify-center rounded text-ink/45 transition hover:bg-surface-muted hover:text-ink"
          title="新建伏笔"
          aria-label="新建伏笔"
          @click="openCreate()"
        >
          <WriterNavIcon name="plus" />
        </button>
      </div>

      <div class="mt-2 flex flex-wrap items-center gap-1">
        <button
          v-for="option in FILTERS"
          :key="option.value"
          type="button"
          class="rounded px-2 py-0.5 text-[11px] transition"
          :class="
            filter === option.value
              ? 'bg-surface-muted font-medium text-ink'
              : 'text-ink/50 hover:bg-surface-muted hover:text-ink'
          "
          @click="filter = option.value"
        >
          {{ option.label }}
          <span class="text-ink/30">{{ counts[option.value] }}</span>
        </button>
        <button
          type="button"
          class="ml-auto flex h-6 w-6 items-center justify-center rounded text-ink/45 transition hover:bg-surface-muted hover:text-ink"
          title="打开伏笔回收站"
          aria-label="回收站"
          @click="emit('openTrash')"
        >
          <WriterNavIcon name="trash" class="h-3.5 w-3.5" />
        </button>
      </div>
    </div>

    <div class="min-h-0 flex-1 overflow-y-auto px-2 pb-3">
      <p
        v-if="error"
        class="mx-1 mb-2 rounded border border-danger/30 bg-danger-soft px-2 py-1 text-[11px] text-danger"
      >
        {{ error.message }}
      </p>

      <div v-if="loading && items.length === 0" class="py-6 text-center text-[11px] text-ink/35">
        正在加载…
      </div>

      <p
        v-else-if="visibleItems.length === 0"
        class="px-1 py-6 text-center text-[11px] text-ink/30"
      >
        {{ query.trim() ? '没有匹配的伏笔。' : '暂无伏笔，点右上角 ＋ 新建。' }}
      </p>

      <ul v-else class="space-y-1">
        <li
          v-for="item in visibleItems"
          :key="item.id"
          class="group cursor-pointer rounded-md border border-transparent px-2.5 py-2 transition hover:border-line hover:bg-surface-muted"
          @click="openEdit(item)"
        >
          <div class="flex items-start gap-2">
            <span
              class="mt-0.5 shrink-0 rounded px-1 text-[9px] leading-4"
              :class="statusClass(item.status)"
            >
              {{ statusLabel(item.status) }}
            </span>
            <span class="min-w-0 flex-1 truncate text-[13px] font-medium text-ink">
              {{ item.title }}
            </span>
            <span class="shrink-0 text-[10px] text-ink/30">{{ formatTime(item.updatedAt) }}</span>
          </div>

          <p
            v-if="item.description"
            class="mt-0.5 truncate text-[11px] text-ink/40"
            :title="item.description"
          >
            {{ item.description }}
          </p>

          <div v-if="item.plantedLocator || item.recoveredLocator" class="mt-1 space-y-0.5">
            <button
              v-if="item.plantedLocator"
              type="button"
              class="block w-full truncate rounded px-1 py-0.5 text-left text-[10px] text-ink/40 transition hover:bg-canvas hover:text-ink"
              :title="`定位埋下位置：${item.plantedLocator.text}`"
              @click.stop="locate(item.plantedLocator)"
            >
              埋下 · {{ item.plantedLocator.documentTitle || '正文' }} · 「{{ item.plantedLocator.text }}」
            </button>
            <button
              v-if="item.recoveredLocator"
              type="button"
              class="block w-full truncate rounded px-1 py-0.5 text-left text-[10px] text-ink/40 transition hover:bg-canvas hover:text-ink"
              :title="`定位回收位置：${item.recoveredLocator.text}`"
              @click.stop="locate(item.recoveredLocator)"
            >
              回收 · {{ item.recoveredLocator.documentTitle || '正文' }} · 「{{ item.recoveredLocator.text }}」
            </button>
          </div>

          <div class="mt-1 hidden items-center gap-1 group-hover:flex">
            <button
              type="button"
              class="rounded p-0.5 text-ink/40 transition hover:bg-canvas hover:text-ink"
              title="编辑伏笔"
              aria-label="编辑伏笔"
              @click.stop="openEdit(item)"
            >
              <WriterNavIcon name="edit" class="h-3.5 w-3.5" />
            </button>
            <button
              v-if="item.status !== 'recovered'"
              type="button"
              class="rounded px-1 text-[11px] text-ink/40 transition hover:bg-canvas hover:text-ink"
              @click.stop="openEdit(item, 'recovered')"
            >
              标记回收
            </button>
            <button
              type="button"
              class="rounded p-0.5 text-danger/60 transition hover:bg-danger-soft hover:text-danger"
              title="删除伏笔"
              aria-label="删除"
              @click.stop="confirmRemove(item)"
            >
              <WriterNavIcon name="trash" class="h-3.5 w-3.5" />
            </button>
          </div>
        </li>
      </ul>
    </div>

    <WriterForeshadowDialog
      :open="dialogOpen"
      :foreshadow="editing"
      :saving="saving"
      :error="formError"
      :preset-status="presetStatus"
      :preset-planted-locator="presetPlanted"
      :capture-locator="captureLocator"
      @submit="submit"
      @close="closeDialog"
      @locate="onDialogLocate"
    />
  </div>
</template>
