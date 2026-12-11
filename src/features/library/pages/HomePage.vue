<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { RouterLink } from 'vue-router'
import { toIpcError } from '@/services/ipc/invoke'
import { listBooks } from '@/features/library/services/books'
import { pickContinueWriting } from '@/features/library/services/continueWriting'
import { listRecentDocuments } from '@/features/writer/services/documents'
import { listWriterWorks } from '@/features/writer/services/writerWorks'
import { listTasks } from '@/features/tasks/services/tasks'
import { getRecentBooks } from '@/features/reader/services/readingProgress'
import { useBookImport } from '@/features/library/composables/useBookImport'
import BookCover from '@/features/library/components/BookCover.vue'
import WriterWorkCover from '@/features/writer/components/WriterWorkCover.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import EmptyState from '@/components/ui/EmptyState.vue'
import ErrorBanner from '@/components/ui/ErrorBanner.vue'
import { buttonVariants } from '@/components/ui/buttonStyles'
import { formatPercent } from '@/utils/format'
import type {
  BookSummary,
  RecentBook,
  RecentDocument,
  TaskSnapshot,
  TaskStatus,
  WriterWork,
} from '@/types/app'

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
const works = ref<WriterWork[]>([])
const recentDocuments = ref<RecentDocument[]>([])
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

const continueWriting = computed(() => pickContinueWriting(works.value, recentDocuments.value))

const continueWritingLink = computed(() => {
  const target = continueWriting.value

  if (!target) return { name: 'writer-desk' }

  return {
    name: 'writer-work',
    params: { workId: target.workId },
    query: target.documentId ? { document: target.documentId } : {},
  }
})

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

function formatUpdatedAt(value: string): string {
  return value.slice(0, 10)
}

async function load() {
  loading.value = true
  loadError.value = null

  try {
    const [loadedBooks, loadedRecent, loadedTasks, loadedWorks, loadedDocuments] =
      await Promise.all([
        listBooks(),
        getRecentBooks(5),
        listTasks(),
        listWriterWorks(),
        listRecentDocuments(1),
      ])

    books.value = loadedBooks
    recent.value = loadedRecent
    tasks.value = loadedTasks
    works.value = loadedWorks
    recentDocuments.value = loadedDocuments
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
        <p class="text-xs tracking-[0.24em] text-accent/80">OVERVIEW</p>
        <h1 class="font-display mt-2 text-3xl font-medium tracking-[0.02em]">
          {{ greeting }}。观其澜，起于微。
        </h1>
        <p class="ui-numeric mt-2 text-sm text-ink/50">{{ dateLabel }}</p>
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
            <p class="ui-numeric mt-1 text-xs text-ink/40">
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

        <div v-if="continueWriting" class="mt-4 flex gap-4">
          <div class="w-24 shrink-0">
            <div class="aspect-[3/4]">
              <WriterWorkCover
                :title="continueWriting.workTitle"
                :author="continueWriting.author"
                :cover-path="continueWriting.coverPath"
                compact
              />
            </div>
          </div>

          <div class="min-w-0 flex-1">
            <p v-if="continueWriting.documentId" class="truncate text-xs text-ink/45">
              {{ continueWriting.workTitle }}
            </p>
            <p class="mt-1 truncate text-lg font-medium">{{ continueWriting.title }}</p>
            <p class="ui-numeric mt-1 text-xs text-ink/40">
              <template v-if="continueWriting.documentId">
                本章 {{ continueWriting.wordCount.toLocaleString('zh-CN') }} 字 · 共
                {{ continueWriting.chapterCount }} 章 · 更新于
                {{ formatUpdatedAt(continueWriting.updatedAt) }}
              </template>
              <template v-else-if="continueWriting.chapterCount > 0">
                共 {{ continueWriting.chapterCount }} 章 ·
                {{ continueWriting.wordCount.toLocaleString('zh-CN') }} 字
              </template>
              <template v-else>还没有章节，先建第一章吧。</template>
            </p>
            <div class="mt-5 flex items-center gap-3">
              <RouterLink :to="continueWritingLink" :class="buttonVariants('primary', 'sm')">
                {{ continueWriting.documentId ? '继续写作' : '打开作品' }}
              </RouterLink>
              <RouterLink to="/writer" class="text-xs text-ink/45 transition hover:text-accent">
                打开码字台 →
              </RouterLink>
            </div>
          </div>
        </div>

        <EmptyState
          v-else
          title="空白也是一种开始。"
          description="从码字台建一部作品，章节会自动保存并保留版本。"
        >
          <RouterLink to="/writer" class="mt-4 text-xs text-accent underline">
            打开码字台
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
          class="ui-cover-link block"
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
          class="ui-surface-interactive flex aspect-[3/4] flex-col items-center justify-center gap-2 rounded-md border border-dashed border-line text-ink/35 transition hover:border-accent/50 hover:text-accent disabled:opacity-40"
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
          <p class="ui-numeric mt-1 truncate text-xs text-ink/45">
            {{ taskLabel(activeTask.kind) }} · {{ statusLabels[activeTask.status] }} ·
            {{ taskProgress(activeTask) }}
          </p>
        </div>
        <RouterLink to="/tasks" class="shrink-0 text-xs text-accent">任务中心 →</RouterLink>
      </div>
    </Card>
  </section>
</template>
