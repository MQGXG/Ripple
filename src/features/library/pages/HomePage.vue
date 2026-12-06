<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { RouterLink } from 'vue-router'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand, toIpcError } from '@/services/ipc/invoke'
import {
  BookSummaryListSchema,
  RecentBookListSchema,
  TaskSnapshotListSchema,
} from '@/services/ipc/schemas'
import { useBookImport } from '@/features/library/composables/useBookImport'
import BookCover from '@/features/library/components/BookCover.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import EmptyState from '@/components/ui/EmptyState.vue'
import ErrorBanner from '@/components/ui/ErrorBanner.vue'
import { buttonVariants } from '@/components/ui/buttonStyles'
import { formatPercent } from '@/utils/format'
import type { BookSummary, RecentBook, TaskSnapshot, TaskStatus } from '@/types/app'

interface ShelfBook {
  id: string
  title: string
  format: string
  coverPath?: string | null
  progress?: number
}

const books = ref<BookSummary[]>([])
const recent = ref<RecentBook[]>([])
const tasks = ref<TaskSnapshot[]>([])
const loading = ref(false)
const loadError = ref<string | null>(null)

const { importing, importStage, error: importError, importBook } = useBookImport(load)

const now = new Date()
const greeting = computed(() => {
  const hour = now.getHours()
  if (hour < 6) return '夜深了'
  if (hour < 12) return '上午好'
  if (hour < 18) return '下午好'
  return '晚上好'
})
const dateLabel = new Intl.DateTimeFormat('zh-CN', {
  month: 'long',
  day: 'numeric',
  weekday: 'long',
}).format(now)

const continueReading = computed(() => {
  const latest = recent.value[0]

  if (latest) {
    const shelf = books.value.find((book) => book.id === latest.bookId)

    return {
      id: latest.bookId,
      title: latest.title,
      authors: shelf?.authors ?? [],
      format: latest.format,
      coverPath: shelf?.coverPath ?? null,
      progress: latest.progressPercent,
      started: true,
    }
  }

  const first = books.value[0]

  if (first) {
    return {
      id: first.id,
      title: first.title,
      authors: first.authors,
      format: first.format,
      coverPath: first.coverPath,
      progress: 0,
      started: false,
    }
  }

  return null
})

const shelfBooks = computed<ShelfBook[]>(() => {
  if (recent.value.length > 0) {
    return recent.value.slice(0, 5).map((book) => ({
      id: book.bookId,
      title: book.title,
      format: book.format,
      coverPath: books.value.find((item) => item.id === book.bookId)?.coverPath ?? null,
      progress: book.progressPercent,
    }))
  }

  return books.value.slice(0, 5).map((book) => ({
    id: book.id,
    title: book.title,
    format: book.format,
    coverPath: book.coverPath,
  }))
})

const activeTask = computed(
  () =>
    tasks.value.find((task) => task.status === 'running' || task.status === 'pending') ??
    tasks.value[0] ??
    null,
)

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

function taskLabel(kind: string): string {
  return kindLabels[kind] ?? kind
}

function taskProgress(task: TaskSnapshot): string {
  return task.total === null ? `${task.processed}` : `${task.processed} / ${task.total}`
}

async function load() {
  loading.value = true
  loadError.value = null

  try {
    const [rawBooks, rawRecent, rawTasks] = await Promise.all([
      invokeCommand<unknown>(Commands.booksList),
      invokeCommand<unknown>(Commands.readerGetRecent, { limit: 5 }),
      invokeCommand<unknown>(Commands.tasksList),
    ])

    books.value = BookSummaryListSchema.parse(rawBooks)
    recent.value = RecentBookListSchema.parse(rawRecent)
    tasks.value = TaskSnapshotListSchema.parse(rawTasks)
  } catch (cause) {
    loadError.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

onMounted(load)
</script>

<template>
  <section class="px-10 py-8">
    <header class="mb-8 flex items-start justify-between gap-6">
      <div>
        <p class="text-xs tracking-[0.2em] text-accent/80">OVERVIEW</p>
        <h1 class="mt-2 text-3xl font-semibold">{{ greeting }}。观其澜，起于微。</h1>
        <p class="mt-2 text-sm text-ink/50">{{ dateLabel }}</p>
        <p v-if="importStage" class="mt-2 text-sm text-accent">{{ importStage }}</p>
      </div>
      <Button class="shrink-0" :disabled="importing" @click="importBook">
        {{ importing ? '导入中…' : '导入书籍' }}
      </Button>
    </header>

    <ErrorBanner :message="loadError ?? importError" />

    <div class="grid gap-4 lg:grid-cols-2">
      <Card>
        <div class="flex items-center justify-between">
          <h2 class="text-sm font-medium">继续阅读</h2>
          <span class="text-[11px] tracking-[0.2em] text-ink/30">READING</span>
        </div>

        <div v-if="continueReading" class="mt-4 flex gap-4">
          <div class="w-24 shrink-0">
            <BookCover
              :title="continueReading.title"
              :format="continueReading.format"
              :cover-path="continueReading.coverPath"
              :progress="continueReading.progress"
            />
          </div>
          <div class="min-w-0 flex-1">
            <p class="truncate text-lg font-medium">{{ continueReading.title }}</p>
            <p class="mt-1 truncate text-xs text-ink/45">
              {{ continueReading.authors.join('、') || '未知作者' }}
            </p>
            <p class="mt-1 text-xs text-ink/40">
              {{
                continueReading.started
                  ? `${formatPercent(continueReading.progress)} · 上次阅读`
                  : '尚未开始'
              }}
            </p>
            <RouterLink
              :to="{ name: 'reader', params: { id: continueReading.id } }"
              :class="buttonVariants('primary', 'sm')"
              class="mt-5"
            >
              {{ continueReading.started ? '继续阅读' : '开始阅读' }}
            </RouterLink>
          </div>
        </div>

        <EmptyState
          v-else
          title="这里还很空。导入第一本书，澜自会起。"
          description="导入后，这里会显示你最近在读的书。"
        >
          <Button
            class="mt-4"
            variant="secondary"
            size="sm"
            :disabled="importing"
            @click="importBook"
          >
            导入第一本书
          </Button>
        </EmptyState>
      </Card>

      <Card>
        <div class="flex items-center justify-between">
          <h2 class="text-sm font-medium">继续写作</h2>
          <span class="text-[11px] tracking-[0.2em] text-ink/30">WRITING</span>
        </div>

        <EmptyState title="空白也是一种开始。" description="写作系统将在 M4 接入。">
          <RouterLink to="/writer" class="mt-4 text-xs text-accent underline">
            查看写作板块
          </RouterLink>
        </EmptyState>
      </Card>
    </div>

    <Card class="mt-4">
      <div class="flex items-center justify-between">
        <h2 class="text-sm font-medium">
          {{ recent.length > 0 ? '最近阅读' : '最近加入' }}
        </h2>
        <RouterLink to="/library" class="text-xs text-ink/40 transition hover:text-accent">
          查看全部 →
        </RouterLink>
      </div>

      <p v-if="loading" class="py-10 text-center text-sm text-ink/45">读取中…</p>
      <EmptyState
        v-else-if="shelfBooks.length === 0"
        title="这里还很空。导入第一本书，澜自会起。"
      />
      <div v-else class="mt-4 grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-6">
        <RouterLink
          v-for="book in shelfBooks"
          :key="book.id"
          :to="{ name: 'reader', params: { id: book.id } }"
        >
          <BookCover
            :title="book.title"
            :format="book.format"
            :cover-path="book.coverPath"
            :progress="book.progress"
          />
        </RouterLink>

        <button
          type="button"
          class="flex aspect-[3/4] flex-col items-center justify-center gap-2 rounded-md border border-dashed border-line text-ink/35 transition hover:border-accent/50 hover:text-accent disabled:opacity-40"
          :disabled="importing"
          @click="importBook"
        >
          <span class="text-3xl font-light">+</span>
          <span class="text-xs">导入</span>
        </button>
      </div>
    </Card>

    <Card v-if="activeTask" class="mt-4" :padded="false">
      <div class="flex items-center justify-between gap-4 px-5 py-4">
        <div class="min-w-0">
          <p class="text-sm font-medium">最近任务</p>
          <p class="mt-1 truncate text-xs text-ink/45">
            {{ taskLabel(activeTask.kind) }} · {{ statusLabels[activeTask.status] }} ·
            {{ taskProgress(activeTask) }}
          </p>
        </div>
        <RouterLink to="/tasks" class="shrink-0 text-xs text-accent">任务中心 →</RouterLink>
      </div>
    </Card>
  </section>
</template>
