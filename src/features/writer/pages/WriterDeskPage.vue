<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'

import ErrorBanner from '@/components/ui/ErrorBanner.vue'
import WriterWorkCard from '@/features/writer/components/WriterWorkCard.vue'
import WriterWorkDialog, {
  type WriterWorkFormValue,
} from '@/features/writer/components/WriterWorkDialog.vue'
import {
  clearWriterWorkCover,
  createWriterWork,
  deleteWriterWork,
  listWriterWorks,
  restoreWriterWork,
  setWriterWorkCover,
  updateWriterWork,
} from '@/features/writer/services/writerWorks'
import { toIpcError } from '@/services/ipc/invoke'
import type { WriterWork } from '@/types/app'

const router = useRouter()

const activeWorks = ref<WriterWork[]>([])
const deletedWorks = ref<WriterWork[]>([])
const loading = ref(false)
const error = ref<string | null>(null)
const view = ref<'desk' | 'trash'>('desk')

const dialogOpen = ref(false)
const dialogMode = ref<'create' | 'edit'>('create')
const editingWork = ref<WriterWork | null>(null)
const saving = ref(false)
const formError = ref<string | null>(null)

const moreOpen = ref(false)

const displayedWorks = computed(() =>
  view.value === 'desk' ? activeWorks.value : deletedWorks.value,
)

onMounted(load)

async function load() {
  loading.value = true
  error.value = null

  try {
    const [active, deleted] = await Promise.all([
      listWriterWorks(false),
      listWriterWorks(true),
    ])
    activeWorks.value = active
    deletedWorks.value = deleted
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

function openWork(id: string) {
  if (view.value === 'trash') return
  void router.push({ name: 'writer-work', params: { workId: id } })
}

function openCreate() {
  moreOpen.value = false
  dialogMode.value = 'create'
  editingWork.value = null
  formError.value = null
  dialogOpen.value = true
}

function openEdit(work: WriterWork) {
  dialogMode.value = 'edit'
  editingWork.value = work
  formError.value = null
  dialogOpen.value = true
}

async function submitWork(value: WriterWorkFormValue) {
  saving.value = true
  formError.value = null

  try {
    const work =
      dialogMode.value === 'create'
        ? await createWriterWork({
            title: value.title,
            author: value.author,
            description: value.description,
          })
        : await updateWriterWork({
            id: editingWork.value?.id ?? '',
            title: value.title,
            author: value.author,
            description: value.description,
          })

    // 作品已经保存；封面失败不能把弹窗留在原地，否则重试会重复创建作品。
    let coverError: string | null = null

    try {
      if (value.coverSourcePath) {
        await setWriterWorkCover(work.id, value.coverSourcePath)
      } else if (value.clearCover) {
        await clearWriterWorkCover(work.id)
      }
    } catch (cause) {
      coverError = toIpcError(cause).message
    }

    dialogOpen.value = false
    await load()

    if (coverError) {
      error.value = `作品已保存，但封面更新失败：${coverError}`
    }
  } catch (cause) {
    formError.value = toIpcError(cause).message
  } finally {
    saving.value = false
  }
}

async function removeWork(work: WriterWork) {
  if (!window.confirm(`将「${work.title}」移入作品回收站？章节不会被删除。`)) return

  try {
    await deleteWriterWork(work.id)
    await load()
  } catch (cause) {
    error.value = toIpcError(cause).message
  }
}

async function restoreWork(id: string) {
  try {
    await restoreWriterWork(id)
    await load()
  } catch (cause) {
    error.value = toIpcError(cause).message
  }
}

function showDesk() {
  view.value = 'desk'
  moreOpen.value = false
}

function showTrash() {
  view.value = 'trash'
  moreOpen.value = false
}
</script>

<template>
  <section class="flex h-full flex-col bg-canvas">
    <header class="flex flex-wrap items-center gap-x-6 gap-y-3 px-8 pb-4 pt-6">
      <div class="flex items-baseline gap-6">
        <button
          type="button"
          class="text-xl font-semibold transition"
          :class="view === 'desk' ? 'text-ink' : 'text-ink/40 hover:text-ink'"
          @click="showDesk"
        >
          码字台
        </button>
        <button
          type="button"
          class="cursor-not-allowed text-xl text-ink/25"
          disabled
          title="备忘录下一轮接入"
        >
          备忘录
        </button>
      </div>

      <div class="ml-auto flex items-center gap-4">
        <span class="flex items-center gap-1.5 text-xs text-ink/40" title="V1 数据只保存在本机">
          <span class="h-1.5 w-1.5 rounded-full bg-accent/60" />
          本地保存
        </span>

        <div class="relative">
          <button
            type="button"
            class="rounded px-2 py-1 text-xs text-ink/55 transition hover:bg-surface-muted hover:text-ink"
            @click="moreOpen = !moreOpen"
          >
            ⋯ 更多操作
          </button>

          <button
            v-if="moreOpen"
            type="button"
            class="fixed inset-0 z-20 cursor-default"
            aria-label="关闭菜单"
            @click="moreOpen = false"
          />
          <div
            v-if="moreOpen"
            class="absolute right-0 top-8 z-30 w-40 rounded-md border border-line bg-surface py-1 text-xs shadow-lg"
          >
            <button
              type="button"
              class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
              @click="openCreate"
            >
              新建作品
            </button>
            <button
              v-if="view === 'desk'"
              type="button"
              class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
              @click="showTrash"
            >
              作品回收
            </button>
            <button
              v-else
              type="button"
              class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
              @click="showDesk"
            >
              返回码字台
            </button>
          </div>
        </div>
      </div>
    </header>

    <div class="min-h-0 flex-1 overflow-y-auto px-8 pb-10">
      <div v-if="error" class="mb-4">
        <ErrorBanner :message="error" />
      </div>

      <div v-if="loading" class="py-20 text-center text-sm text-ink/40">正在加载作品…</div>

      <template v-else>
        <p
          v-if="view === 'desk' && displayedWorks.length === 0"
          class="mb-4 text-sm text-ink/45"
        >
          还没有作品，先建一本；章节会自动归入这本作品。
        </p>

        <div
          v-else-if="view === 'trash' && displayedWorks.length === 0"
          class="py-16 text-center text-sm text-ink/40"
        >
          作品回收站为空。
        </div>

        <div
          class="grid grid-cols-2 gap-x-6 gap-y-8 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5"
        >
          <button
            v-if="view === 'desk'"
            type="button"
            class="flex aspect-[3/4] flex-col items-center justify-center rounded-md border border-dashed border-line text-ink/35 transition hover:border-accent/60 hover:bg-surface-muted hover:text-accent"
            @click="openCreate"
          >
            <span class="text-4xl font-light leading-none">＋</span>
            <span class="mt-3 text-xs">新建作品</span>
          </button>

          <WriterWorkCard
            v-for="work in displayedWorks"
            :key="work.id"
            :work="work"
            :deleted="view === 'trash'"
            @open="openWork"
            @edit="openEdit"
            @remove="removeWork"
            @restore="restoreWork"
          />
        </div>
      </template>
    </div>

    <WriterWorkDialog
      :open="dialogOpen"
      :mode="dialogMode"
      :work="editingWork"
      :saving="saving"
      :error="formError"
      @close="dialogOpen = false"
      @submit="submitWork"
    />
  </section>
</template>
