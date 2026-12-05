<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'
import { RouterLink } from 'vue-router'
import { open } from '@tauri-apps/plugin-dialog'
import type { UnlistenFn } from '@tauri-apps/api/event'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand, toIpcError } from '@/services/ipc/invoke'
import { onTaskProgress } from '@/services/ipc/events'
import {
  AppInfoSchema,
  BookImportResultSchema,
  BookSummaryListSchema,
  RecentBookListSchema,
  StorageInfoSchema,
  TaskSnapshotListSchema,
} from '@/services/ipc/schemas'
import type { AppInfo, BookSummary, RecentBook, StorageInfo, TaskSnapshot } from '@/types/app'
import { formatBytes, formatPercent } from '@/utils/format'

const appInfo = ref<AppInfo | null>(null)
const storage = ref<StorageInfo | null>(null)
const books = ref<BookSummary[]>([])
const recent = ref<RecentBook[]>([])
const tasks = ref<TaskSnapshot[]>([])
const error = ref<string | null>(null)
const loading = ref(false)
const importing = ref(false)
const importStage = ref<string | null>(null)
let unlistenProgress: UnlistenFn | null = null

async function load() {
  loading.value = true
  error.value = null

  try {
    const [rawAppInfo, rawStorage, rawBooks, rawTasks, rawRecent] = await Promise.all([
      invokeCommand<unknown>(Commands.systemGetAppInfo),
      invokeCommand<unknown>(Commands.systemGetStorageInfo),
      invokeCommand<unknown>(Commands.booksList),
      invokeCommand<unknown>(Commands.tasksList),
      invokeCommand<unknown>(Commands.readerGetRecent, { limit: 5 }),
    ])

    appInfo.value = AppInfoSchema.parse(rawAppInfo)
    storage.value = StorageInfoSchema.parse(rawStorage)
    books.value = BookSummaryListSchema.parse(rawBooks)
    tasks.value = TaskSnapshotListSchema.parse(rawTasks)
    recent.value = RecentBookListSchema.parse(rawRecent)
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

async function importBook() {
  if (importing.value) return

  importing.value = true
  importStage.value = null
  error.value = null

  try {
    const selected = await open({
      multiple: false,
      directory: false,
      filters: [{ name: '书籍', extensions: ['epub', 'pdf', 'txt', 'md'] }],
    })
    const path = Array.isArray(selected) ? selected[0] : selected

    if (!path) return

    const rawBook = await invokeCommand<unknown>(Commands.booksImport, { path })
    const result = BookImportResultSchema.parse(rawBook)

    importStage.value = `已导入《${result.book.title}》`
    await load()
  } catch (cause) {
    const ipcError = toIpcError(cause)
    error.value =
      ipcError.code === 'BOOK_ALREADY_IMPORTED' ? ipcError.message : `导入失败：${ipcError.message}`
  } finally {
    importing.value = false
  }
}

onMounted(() => {
  void load()

  void onTaskProgress((payload) => {
    if (payload.kind === 'book_import' && payload.message) {
      importStage.value = payload.message
    }
  }).then((unlisten) => {
    unlistenProgress = unlisten
  })
})

onUnmounted(() => {
  unlistenProgress?.()
})
</script>

<template>
  <section class="px-10 py-8">
    <header class="mb-8 flex items-start justify-between gap-6">
      <div>
        <p class="text-xs tracking-[0.2em] text-teal/80">OVERVIEW</p>
        <h1 class="mt-2 text-3xl font-semibold">观澜</h1>
        <p class="mt-2 max-w-xl text-sm text-ink/60">书库总览。导入一本书，澜自会起。</p>
        <p v-if="importStage" class="mt-2 text-sm text-teal">{{ importStage }}</p>
      </div>
      <button
        type="button"
        class="shrink-0 rounded-md bg-teal px-4 py-2 text-sm font-medium text-ivory transition hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50"
        :disabled="importing"
        @click="importBook"
      >
        {{ importing ? '导入中…' : '导入书籍' }}
      </button>
    </header>

    <p
      v-if="error"
      class="mb-4 rounded-md border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700"
    >
      {{ error }}
    </p>

    <div class="grid gap-4 lg:grid-cols-2">
      <div class="rounded-lg border border-stone/60 bg-white/60 p-5">
        <h2 class="text-sm font-medium">运行环境</h2>
        <p v-if="loading" class="mt-3 text-sm text-ink/50">读取中…</p>
        <dl v-else-if="appInfo" class="mt-3 grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 text-sm">
          <dt class="text-ink/50">应用</dt>
          <dd>{{ appInfo.name }}</dd>
          <dt class="text-ink/50">版本</dt>
          <dd>{{ appInfo.version }}</dd>
          <dt class="text-ink/50">任务</dt>
          <dd>{{ tasks.length }} 个</dd>
        </dl>
      </div>

      <div class="rounded-lg border border-stone/60 bg-white/60 p-5">
        <h2 class="text-sm font-medium">资料库</h2>
        <dl v-if="storage" class="mt-3 grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 text-sm">
          <dt class="text-ink/50">根目录</dt>
          <dd class="break-all">{{ storage.libraryRoot }}</dd>
          <dt class="text-ink/50">数据库</dt>
          <dd class="break-all">{{ storage.databasePath }}</dd>
          <dt class="text-ink/50">大小</dt>
          <dd>{{ formatBytes(storage.databaseSizeBytes) }}</dd>
          <dt class="text-ink/50">书籍</dt>
          <dd>{{ storage.bookCount }} 本</dd>
        </dl>
      </div>
    </div>

    <div v-if="recent.length > 0" class="mt-4 rounded-lg border border-stone/60 bg-white/60 p-5">
      <div class="flex items-center justify-between">
        <h2 class="text-sm font-medium">最近阅读</h2>
        <span class="text-xs text-ink/40">{{ recent.length }} 本</span>
      </div>
      <ul class="mt-3 divide-y divide-stone/40">
        <li v-for="item in recent" :key="item.bookId" class="text-sm">
          <RouterLink
            :to="{ name: 'reader', params: { id: item.bookId } }"
            class="flex items-center justify-between py-2 transition hover:text-teal"
          >
            <span class="truncate">{{ item.title }}</span>
            <span class="text-xs tabular-nums text-ink/40">
              {{ formatPercent(item.progressPercent) }}
            </span>
          </RouterLink>
        </li>
      </ul>
    </div>

    <div class="mt-4 rounded-lg border border-stone/60 bg-white/60 p-5">
      <h2 class="text-sm font-medium">目录结构</h2>
      <dl v-if="storage" class="mt-3 grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 text-sm">
        <dt class="text-ink/50">书籍</dt>
        <dd class="break-all">{{ storage.booksDir }}</dd>
        <dt class="text-ink/50">附件</dt>
        <dd class="break-all">{{ storage.attachmentsDir }}</dd>
        <dt class="text-ink/50">封面</dt>
        <dd class="break-all">{{ storage.coversDir }}</dd>
        <dt class="text-ink/50">缓存</dt>
        <dd class="break-all">{{ storage.cacheDir }}</dd>
        <dt class="text-ink/50">备份</dt>
        <dd class="break-all">{{ storage.backupsDir }}</dd>
      </dl>
    </div>

    <div class="mt-4 rounded-lg border border-stone/60 bg-white/60 p-5">
      <div class="flex items-center justify-between">
        <h2 class="text-sm font-medium">书库</h2>
        <span class="text-xs text-ink/40">{{ books.length }} 本</span>
      </div>

      <p v-if="!loading && books.length === 0" class="mt-6 py-8 text-center text-sm text-ink/45">
        这里还很空。导入第一本书，澜自会起。
      </p>
      <ul v-else class="mt-3 divide-y divide-stone/40">
        <li
          v-for="book in books"
          :key="book.id"
          class="flex items-center justify-between gap-3 py-2 text-sm"
        >
          <RouterLink
            :to="{ name: 'reader', params: { id: book.id } }"
            class="min-w-0 flex-1 truncate transition hover:text-teal"
          >
            {{ book.title }}
          </RouterLink>
          <div class="flex shrink-0 items-center gap-3 text-xs">
            <span v-if="book.isFavorite" class="text-teal">已收藏</span>
            <RouterLink
              :to="{ name: 'book-detail', params: { id: book.id } }"
              class="text-ink/40 transition hover:text-teal"
            >
              详情
            </RouterLink>
            <RouterLink
              :to="{ name: 'reader', params: { id: book.id } }"
              class="text-ink/40 transition hover:text-teal"
            >
              阅读
            </RouterLink>
          </div>
        </li>
      </ul>
    </div>
  </section>
</template>
