<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'

import ContextMenu from '@/components/ui/ContextMenu.vue'
import { useContextMenu } from '@/components/ui/useContextMenu'
import WriterNavIcon from '@/features/writer/components/WriterNavIcon.vue'
import WriterOutlineDialog from '@/features/writer/components/WriterOutlineDialog.vue'
import {
  createDocument,
  deleteDocument,
  listOutlineDocuments,
} from '@/features/writer/services/documents'
import { toIpcError } from '@/services/ipc/invoke'
import type { OutlineCategory, OutlineDocument } from '@/types/app'

const props = defineProps<{
  workId: string
  activeDocumentId: string | null
}>()

const emit = defineEmits<{
  openDocument: [id: string]
  /** 打开统一回收站并预选「大纲」类型。 */
  openTrash: []
  changed: []
  /** 大纲被删除；外层负责清理已打开的同名文档。 */
  deleted: [id: string]
}>()

const items = ref<OutlineDocument[]>([])
const loading = ref(false)
const error = ref<string | null>(null)
const filter = ref<OutlineCategory | 'all'>('all')
const dialogOpen = ref(false)
const creating = ref(false)
const createError = ref<string | null>(null)

const CATEGORY_LABELS: Record<OutlineCategory, string> = {
  work: '作品大纲',
  volume: '分卷大纲',
  chapter: '章节大纲',
  idea: '灵感记录',
  character: '角色设定',
  other: '其他大纲',
}

const FILTERS: Array<{ value: OutlineCategory | 'all'; label: string }> = [
  { value: 'all', label: '全部' },
  { value: 'work', label: '作品大纲' },
  { value: 'volume', label: '分卷大纲' },
  { value: 'chapter', label: '章节大纲' },
  { value: 'idea', label: '灵感记录' },
  { value: 'character', label: '角色设定' },
  { value: 'other', label: '其他大纲' },
]

const counts = computed(() => {
  const result: Record<OutlineCategory | 'all', number> = {
    all: items.value.length,
    work: 0,
    volume: 0,
    chapter: 0,
    idea: 0,
    character: 0,
    other: 0,
  }

  for (const item of items.value) result[item.category] += 1

  return result
})

const visibleItems = computed(() =>
  filter.value === 'all' ? items.value : items.value.filter((item) => item.category === filter.value),
)

onMounted(() => {
  void load()
})

watch(
  () => props.workId,
  () => {
    filter.value = 'all'
    void load()
  },
)

async function load() {
  if (!props.workId) return

  loading.value = true
  error.value = null

  try {
    items.value = await listOutlineDocuments(props.workId)
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

/** 回收站统一由外层浮层承载，这里只请求打开并预选「大纲」。 */
function openTrash() {
  emit('openTrash')
}

/** 侧栏「＋」入口：打开新建大纲弹窗。 */
function openCreate() {
  createError.value = null
  dialogOpen.value = true
}

function closeCreate() {
  if (creating.value) return
  dialogOpen.value = false
  createError.value = null
}

async function submitCreate(value: { title: string; category: Exclude<OutlineCategory, 'character'> }) {
  if (creating.value) return

  creating.value = true
  createError.value = null

  try {
    const created = await createDocument({
      workId: props.workId,
      title: value.title,
      outlineKind: value.category,
    })

    dialogOpen.value = false
    // 新建后直接进入编辑，列表同步刷新。
    filter.value = value.category
    await load()
    emit('openDocument', created.id)
    emit('changed')
  } catch (cause) {
    createError.value = toIpcError(cause).message
  } finally {
    creating.value = false
  }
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

function categoryLabel(category: OutlineCategory): string {
  return CATEGORY_LABELS[category]
}

const menu = useContextMenu()
const menuItem = ref<OutlineDocument | null>(null)

/** 列表右键菜单：目前提供删除，删除后进入大纲回收站。 */
function openItemMenu(event: MouseEvent, item: OutlineDocument) {
  menuItem.value = item
  menu.openAt(event, [{ id: 'delete', label: '删除大纲', danger: true }])
}

async function onMenuSelect(id: string) {
  const target = menuItem.value
  menu.close()
  menuItem.value = null

  if (id !== 'delete' || !target) return
  if (!window.confirm(`删除大纲「${target.title}」？删除后可在「回收站 → 大纲」恢复。`)) return

  try {
    await deleteDocument(target.id)
    emit('deleted', target.id)
    await load()
    emit('changed')
  } catch (cause) {
    error.value = toIpcError(cause).message
  }
}

defineExpose({ openCreate, reload: load })
</script>

<template>
  <div class="flex h-full flex-col">
    <!-- 分类筛选：全部 / 作品 / 分卷 / 章节 / 灵感 / 角色设定 / 其他 -->
    <div class="flex shrink-0 flex-wrap items-center gap-1 border-b border-line px-2 py-2">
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
        title="打开大纲回收站"
        aria-label="回收站"
        @click="openTrash"
      >
        <WriterNavIcon name="trash" class="h-3.5 w-3.5" />
      </button>
    </div>

    <div class="min-h-0 flex-1 overflow-y-auto px-2 py-2">
      <p v-if="error" class="mx-1 mt-1 rounded border border-danger/30 bg-danger-soft px-2 py-1 text-[11px] text-danger">
        {{ error }}
      </p>

      <div v-if="loading && items.length === 0" class="py-6 text-center text-[11px] text-ink/35">
        正在加载…
      </div>

      <p
        v-else-if="visibleItems.length === 0"
        class="px-1 py-6 text-center text-[11px] text-ink/30"
      >
        {{ filter === 'all' ? '暂无大纲，点右上角 ＋ 新建' : '该分类下暂无大纲' }}
      </p>

      <ul v-else class="space-y-1">
        <li v-for="item in visibleItems" :key="item.id">
          <button
            type="button"
            class="block w-full rounded-md border px-2.5 py-1.5 text-left transition"
            :class="
              activeDocumentId === item.id
                ? 'border-accent/40 bg-surface-muted'
                : 'border-transparent hover:border-line hover:bg-surface-muted'
            "
            @click="emit('openDocument', item.id)"
            @contextmenu.prevent="openItemMenu($event, item)"
          >
            <div class="flex items-center justify-between gap-2">
              <span class="min-w-0 flex-1 truncate text-xs font-medium text-ink">
                {{ item.title }}
              </span>
              <span class="shrink-0 text-[10px] text-ink/40">{{ categoryLabel(item.category) }}</span>
            </div>
            <div class="mt-0.5 flex items-center justify-between gap-2 text-[10px] text-ink/35">
              <span>{{ item.wordCount }} 字</span>
              <span>{{ formatTime(item.updatedAt) }}</span>
            </div>
          </button>
        </li>
      </ul>
    </div>

    <WriterOutlineDialog
      :open="dialogOpen"
      :creating="creating"
      :error="createError"
      @submit="submitCreate"
      @close="closeCreate"
    />

    <ContextMenu
      :open="menu.open.value"
      :x="menu.x.value"
      :y="menu.y.value"
      :items="menu.items.value"
      @select="onMenuSelect"
      @close="menu.close"
    />
  </div>
</template>
