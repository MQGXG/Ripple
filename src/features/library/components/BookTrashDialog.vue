<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import Button from '@/components/ui/Button.vue'
import BookCover from '@/features/library/components/BookCover.vue'
import {
  listDeletedBooks,
  purgeAllDeletedBooks,
  purgeBook,
  restoreBook,
} from '@/features/library/services/books'
import { toIpcError } from '@/services/ipc/invoke'
import type { TrashBook } from '@/types/app'
import { formatBytes } from '@/utils/format'

const props = defineProps<{
  open: boolean
}>()

const emit = defineEmits<{
  close: []
  changed: []
}>()

const books = ref<TrashBook[]>([])
const loading = ref(false)
const busyId = ref<string | null>(null)
const clearing = ref(false)
const error = ref<string | null>(null)

const totalSize = computed(() =>
  books.value.reduce((sum, book) => sum + book.fileSize, 0),
)

async function load() {
  loading.value = true
  error.value = null

  try {
    books.value = await listDeletedBooks()
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

watch(
  () => props.open,
  (open) => {
    if (open) void load()
  },
)

function onKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape' && props.open) emit('close')
}

onMounted(() => document.addEventListener('keydown', onKeydown))
onBeforeUnmount(() => document.removeEventListener('keydown', onKeydown))

async function restore(book: TrashBook) {
  if (busyId.value) return

  busyId.value = book.id
  error.value = null

  try {
    await restoreBook(book.id)
    books.value = books.value.filter((item) => item.id !== book.id)
    emit('changed')
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    busyId.value = null
  }
}

async function purge(book: TrashBook) {
  if (busyId.value) return

  if (!window.confirm(`彻底删除《${book.title}》？文件会从磁盘移除，无法恢复。`)) {
    return
  }

  busyId.value = book.id
  error.value = null

  try {
    await purgeBook(book.id)
    books.value = books.value.filter((item) => item.id !== book.id)
    emit('changed')
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    busyId.value = null
  }
}

async function clearAll() {
  if (clearing.value || books.value.length === 0) return

  if (
    !window.confirm(
      `清空回收站？${books.value.length} 本书的文件会从磁盘移除，无法恢复。`,
    )
  ) {
    return
  }

  clearing.value = true
  error.value = null

  try {
    await purgeAllDeletedBooks()
    books.value = []
    emit('changed')
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    clearing.value = false
  }
}

function formatDate(value: string): string {
  const date = new Date(value)

  if (Number.isNaN(date.getTime())) return value

  return date.toLocaleDateString('zh-CN', {
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
  })
}
</script>

<template>
  <div
    v-if="open"
    class="fixed inset-0 z-50 flex items-center justify-center bg-canvas/80 p-4 backdrop-blur-sm"
    @click.self="emit('close')"
  >
    <div
      class="flex max-h-[86vh] w-full max-w-3xl flex-col overflow-hidden rounded-2xl border border-line bg-canvas shadow-xl"
      role="dialog"
      aria-modal="true"
      aria-labelledby="book-trash-title"
    >
      <header class="flex items-start justify-between gap-4 border-b border-line px-5 py-4">
        <div class="min-w-0">
          <h2 id="book-trash-title" class="text-sm font-medium">回收站</h2>
          <p class="mt-1 text-xs leading-5 text-ink/45">
            删除的书保留托管文件，可随时恢复；彻底删除后文件会从磁盘移除。
          </p>
        </div>
        <button
          type="button"
          class="shrink-0 rounded-md px-2 py-1 text-xs text-ink/45 transition hover:bg-ink/5 hover:text-ink"
          @click="emit('close')"
        >
          关闭
        </button>
      </header>

      <div class="min-h-0 flex-1 overflow-y-auto p-5">
        <p v-if="loading" class="py-10 text-center text-sm text-ink/45">加载中…</p>
        <p v-else-if="books.length === 0" class="py-10 text-center text-sm text-ink/45">
          回收站是空的
        </p>
        <ul v-else class="space-y-2">
          <li
            v-for="book in books"
            :key="book.id"
            class="flex items-center gap-3 rounded-xl border border-line bg-surface px-3 py-2.5"
          >
            <div class="h-14 w-10 shrink-0">
              <BookCover
                :title="book.title"
                :format="book.format"
                :cover-path="book.coverPath"
                hide-meta
              />
            </div>

            <div class="min-w-0 flex-1">
              <p class="truncate text-sm font-medium text-ink">{{ book.title }}</p>
              <p class="mt-1 truncate text-xs text-ink/45">
                {{ book.authors.length > 0 ? book.authors.join(' / ') : '未知作者' }}
                <span class="mx-1 text-ink/20">·</span>
                {{ formatBytes(book.fileSize) }}
              </p>
              <p class="mt-0.5 text-[11px] text-ink/35">
                删除于 {{ formatDate(book.deletedAt) }}
              </p>
            </div>

            <div class="flex shrink-0 gap-1">
              <button
                type="button"
                class="rounded-md px-2 py-1 text-xs text-accent transition hover:bg-accent/10 disabled:opacity-40"
                :disabled="busyId !== null"
                @click="restore(book)"
              >
                恢复
              </button>
              <button
                type="button"
                class="rounded-md px-2 py-1 text-xs text-ink/50 transition hover:bg-ink/5 hover:text-ink disabled:opacity-40"
                :disabled="busyId !== null"
                @click="purge(book)"
              >
                彻底删除
              </button>
            </div>
          </li>
        </ul>

        <p v-if="error" class="mt-3 text-xs text-danger">{{ error }}</p>
      </div>

      <footer class="flex items-center justify-between gap-3 border-t border-line px-5 py-3">
        <p class="text-xs text-ink/40">
          {{ books.length }} 本 · {{ formatBytes(totalSize) }}
        </p>
        <div class="flex gap-2">
          <Button
            variant="ghost"
            size="sm"
            :disabled="clearing || books.length === 0"
            @click="clearAll"
          >
            {{ clearing ? '清空中…' : '清空回收站' }}
          </Button>
          <Button variant="secondary" size="sm" @click="emit('close')">关闭</Button>
        </div>
      </footer>
    </div>
  </div>
</template>
