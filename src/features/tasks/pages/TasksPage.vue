<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'
import type { UnlistenFn } from '@tauri-apps/api/event'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand, toIpcError } from '@/services/ipc/invoke'
import { onTaskCompleted, onTaskFailed, onTaskProgress } from '@/services/ipc/events'
import { TaskSnapshotListSchema } from '@/services/ipc/schemas'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import EmptyState from '@/components/ui/EmptyState.vue'
import ErrorBanner from '@/components/ui/ErrorBanner.vue'
import PageHeader from '@/components/ui/PageHeader.vue'
import type { TaskSnapshot, TaskStatus } from '@/types/app'

const tasks = ref<TaskSnapshot[]>([])
const loading = ref(false)
const error = ref<string | null>(null)
let unlisteners: UnlistenFn[] = []

const kindLabels: Record<string, string> = {
  book_import: '导入书籍',
}

const statusLabels: Record<TaskStatus, string> = {
  pending: '等待',
  running: '进行中',
  completed: '已完成',
  failed: '失败',
  cancelled: '已取消',
}

function statusClass(status: TaskStatus): string {
  switch (status) {
    case 'completed':
      return 'text-accent'
    case 'failed':
      return 'text-danger'
    case 'running':
      return 'text-ink/70'
    default:
      return 'text-ink/40'
  }
}

function progressText(task: TaskSnapshot): string {
  return task.total === null ? `${task.processed}` : `${task.processed} / ${task.total}`
}

function progressWidth(task: TaskSnapshot): string {
  if (task.total === null || task.total <= 0) return '0%'
  return `${Math.min(100, Math.round((task.processed / task.total) * 100))}%`
}

function updateTask(id: string, updater: (task: TaskSnapshot) => TaskSnapshot) {
  tasks.value = tasks.value.map((task) => (task.id === id ? updater(task) : task))
}

async function load() {
  loading.value = true
  error.value = null

  try {
    const raw = await invokeCommand<unknown>(Commands.tasksList)
    tasks.value = TaskSnapshotListSchema.parse(raw)
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

onMounted(async () => {
  await load()

  unlisteners = await Promise.all([
    onTaskProgress((payload) => {
      updateTask(payload.taskId, (task) => ({
        ...task,
        status: 'running',
        processed: payload.processed,
        total: payload.total,
        message: payload.message,
      }))
    }),
    onTaskCompleted((payload) => {
      updateTask(payload.taskId, (task) => ({
        ...task,
        status: 'completed',
        processed: task.total ?? task.processed,
      }))
    }),
    onTaskFailed((payload) => {
      updateTask(payload.taskId, (task) => ({
        ...task,
        status: 'failed',
        message: payload.message,
      }))
    }),
  ])
})

onUnmounted(() => {
  for (const unlisten of unlisteners) unlisten()
  unlisteners = []
})
</script>

<template>
  <section class="px-10 py-8">
    <PageHeader
      eyebrow="TASKS"
      title="任务"
      description="导入等长任务的当前进度。任务只存在于本次运行中，重启后清空。"
    >
      <template #actions>
        <Button variant="secondary" :disabled="loading" @click="load">
          {{ loading ? '刷新中…' : '刷新' }}
        </Button>
      </template>
    </PageHeader>

    <ErrorBanner :message="error" />

    <Card>
      <p v-if="loading" class="py-10 text-center text-sm text-ink/45">读取中…</p>
      <EmptyState v-else-if="tasks.length === 0" title="当前没有任务。" />
      <ul v-else class="divide-y divide-line/60">
        <li v-for="task in tasks" :key="task.id" class="py-3">
          <div class="flex items-center justify-between gap-4">
            <div class="min-w-0">
              <p class="text-sm font-medium">
                {{ kindLabels[task.kind] ?? task.kind }}
              </p>
              <p class="mt-1 truncate text-xs text-ink/35">{{ task.id }}</p>
            </div>
            <span class="shrink-0 text-xs" :class="statusClass(task.status)">
              {{ statusLabels[task.status] }}
            </span>
          </div>

          <div class="mt-3 flex items-center gap-3">
            <div class="h-1.5 flex-1 overflow-hidden rounded-full bg-surface-muted">
              <div
                class="h-full rounded-full bg-accent/60 transition-all"
                :style="{ width: progressWidth(task) }"
              ></div>
            </div>
            <span class="w-20 shrink-0 text-right text-xs tabular-nums text-ink/45">
              {{ progressText(task) }}
            </span>
          </div>

          <p v-if="task.message" class="mt-2 text-xs text-ink/45">{{ task.message }}</p>
        </li>
      </ul>
    </Card>
  </section>
</template>
