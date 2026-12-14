<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { notify } from '@/composables/useNotice'
import { useFileDropZone } from '@/composables/useFileDropZone'
import { open, save } from '@/platform/dialog'
import {
  COVER_IMAGE_EXTENSIONS,
  COVER_IMAGE_UNSUPPORTED_MESSAGE,
  firstCoverImagePath,
} from '@/utils/coverImage'
import BookCover from '@/features/library/components/BookCover.vue'
import { clearBookCover, setBookCover } from '@/features/library/services/bookCovers'
import {
  bookFileFilter,
  exportBookFile,
  readableBookFile,
} from '@/features/library/services/books'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand, toIpcError } from '@/services/ipc/invoke'
import {
  BookDetailSchema,
  BookFileListSchema,
  ReadingProgressSchema,
} from '@/services/ipc/schemas'
import { formatBytes } from '@/utils/format'
import type { BookDetail, BookFile, ReadingProgress } from '@/types/app'

const props = defineProps<{
  bookId: string
  groupName: string
}>()

const emit = defineEmits<{
  close: []
  deleted: []
  changed: []
}>()

const router = useRouter()
const loading = ref(true)
const error = ref<string | null>(null)
const book = ref<BookDetail | null>(null)
const files = ref<BookFile[]>([])
const progress = ref<ReadingProgress | null>(null)
const confirmingDelete = ref(false)
const deleting = ref(false)
const coverBusy = ref(false)
const coverDropTarget = ref<HTMLElement | null>(null)
const exporting = ref(false)
const actionError = ref<string | null>(null)

const { dragOver: coverDragOver } = useFileDropZone({
  target: coverDropTarget,
  enabled: () => !coverBusy.value && Boolean(book.value),
  onDrop: (paths) => void applyDroppedCover(paths),
})

const fileSize = computed(() =>
  files.value.reduce((total, file) => total + file.fileSize, 0),
)
const progressPercent = computed(() =>
  Math.round((progress.value?.progressPercent ?? 0) * 100),
)

async function load() {
  loading.value = true
  error.value = null

  try {
    const [rawBook, rawFiles] = await Promise.all([
      invokeCommand<unknown>(Commands.booksGet, { id: props.bookId }),
      invokeCommand<unknown>(Commands.booksGetFiles, { id: props.bookId }),
    ])
    book.value = BookDetailSchema.parse(rawBook)
    files.value = BookFileListSchema.parse(rawFiles)

    try {
      const rawProgress = await invokeCommand<unknown>(Commands.readerGetProgress, {
        bookId: props.bookId,
      })
      progress.value =
        rawProgress === null || rawProgress === undefined
          ? null
          : ReadingProgressSchema.parse(rawProgress)
    } catch {
      progress.value = null
    }
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

async function applyCoverPath(path: string) {
  if (coverBusy.value) return

  coverBusy.value = true

  try {
    book.value = await setBookCover(props.bookId, path)
    notify.success('封面已更新')
    emit('changed')
  } catch (cause) {
    notify.error(toIpcError(cause).message)
  } finally {
    coverBusy.value = false
  }
}

async function changeCover() {
  if (coverBusy.value) return

  const selected = await open({
    multiple: false,
    directory: false,
    filters: [{ name: '图片', extensions: [...COVER_IMAGE_EXTENSIONS] }],
  })
  const path = Array.isArray(selected) ? selected[0] : selected

  if (!path) return

  await applyCoverPath(path)
}

async function applyDroppedCover(paths: string[]) {
  if (coverBusy.value) return

  const path = firstCoverImagePath(paths)

  if (!path) {
    notify.error(COVER_IMAGE_UNSUPPORTED_MESSAGE)
    return
  }

  await applyCoverPath(path)
}

async function removeCover() {
  if (coverBusy.value || !book.value?.coverPath) return

  coverBusy.value = true

  try {
    book.value = await clearBookCover(props.bookId)
    notify.success('封面已移除')
    emit('changed')
  } catch (cause) {
    notify.error(toIpcError(cause).message)
  } finally {
    coverBusy.value = false
  }
}

async function exportOriginal() {
  const current = book.value
  if (!current || exporting.value) return

  const file = readableBookFile(files.value)

  if (!file) {
    actionError.value = '这本书没有可导出的文件'
    return
  }

  const format = file.fileFormat.toLowerCase()
  const path = await save({
    defaultPath: file.originalFilename || `${current.title}.${format}`,
    filters: [bookFileFilter(format)],
  })

  if (!path) return

  exporting.value = true
  actionError.value = null

  try {
    const result = await exportBookFile(current.id, path)
    notify.success(`已导出到 ${result.path}`, { duration: 6000 })
  } catch (cause) {
    actionError.value = toIpcError(cause).message
  } finally {
    exporting.value = false
  }
}

async function removeBook() {
  if (deleting.value) return

  deleting.value = true
  error.value = null

  try {
    await invokeCommand<void>(Commands.booksDelete, { id: props.bookId })
    emit('deleted')
    emit('close')
  } catch (cause) {
    error.value = toIpcError(cause).message
    deleting.value = false
    confirmingDelete.value = false
  }
}

function openReader() {
  if (!book.value) return

  emit('close')
  void router.push({ name: 'reader', params: { id: book.value.id } })
}

function openDetailPage() {
  if (!book.value) return

  emit('close')
  void router.push({ name: 'book-detail', params: { id: book.value.id } })
}

onMounted(load)
</script>

<template>
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-canvas/80 p-4 backdrop-blur-sm"
    role="dialog"
    aria-modal="true"
    aria-label="书籍详情"
    @click.self="emit('close')"
  >
    <section
      class="flex max-h-[88vh] w-full max-w-3xl flex-col overflow-hidden rounded-2xl border border-line bg-canvas shadow-2xl"
    >
      <header class="flex items-center justify-between gap-3 border-b border-line px-5 py-3">
        <h2 class="text-sm font-medium">书籍详情</h2>
        <button
          type="button"
          class="flex h-8 w-8 items-center justify-center rounded-full text-ink/45 transition hover:bg-surface-muted hover:text-ink"
          aria-label="关闭书籍详情"
          @click="emit('close')"
        >
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" class="h-4 w-4">
            <path d="M6 6l12 12M18 6 6 18" />
          </svg>
        </button>
      </header>

      <div class="min-h-0 flex-1 overflow-y-auto p-5">
        <p v-if="loading" class="py-16 text-center text-sm text-ink/45">读取中…</p>
        <p v-else-if="error" class="rounded-md border border-danger-border bg-danger-soft px-3 py-2 text-sm text-danger">
          {{ error }}
        </p>

        <template v-else-if="book">
          <div class="flex flex-col gap-5 sm:flex-row">
            <div
              ref="coverDropTarget"
              data-file-drop-zone="cover"
              class="relative w-32 shrink-0 self-center rounded-xl p-1 transition sm:self-start"
              :class="coverDragOver ? 'ring-2 ring-accent' : ''"
            >
              <BookCover
                :title="book.title"
                :format="book.format"
                :progress="progress?.progressPercent"
                :cover-path="book.coverPath"
                hide-meta
              />
              <div
                v-if="coverDragOver"
                class="pointer-events-none absolute inset-0 flex items-center justify-center rounded-xl border border-dashed border-accent bg-accent/10 px-2 text-center text-[11px] font-medium text-accent"
              >
                松开设为封面
              </div>
              <div class="mt-2 flex flex-col gap-1">
                <button
                  type="button"
                  class="rounded-md border border-line px-2 py-1 text-[11px] text-ink/55 transition hover:border-accent/40 hover:text-accent disabled:opacity-50"
                  :disabled="coverBusy"
                  @click="changeCover"
                >
                  {{ coverBusy ? '处理中…' : book.coverPath ? '更换封面' : '选择封面' }}
                </button>
                <button
                  v-if="book.coverPath"
                  type="button"
                  class="rounded-md px-2 py-1 text-[11px] text-ink/40 transition hover:bg-surface-muted hover:text-ink disabled:opacity-50"
                  :disabled="coverBusy"
                  @click="removeCover"
                >
                  移除封面
                </button>
              </div>
              <p class="mt-1 text-center text-[10px] text-ink/35">可拖入图片设封面</p>
            </div>

            <div class="min-w-0 flex-1">
              <h3 class="text-xl font-semibold leading-7">{{ book.title }}</h3>
              <p v-if="book.subtitle" class="mt-1 text-sm text-ink/55">{{ book.subtitle }}</p>
              <p class="mt-2 text-sm text-ink/55">
                {{ book.authors.length > 0 ? book.authors.join(' / ') : '未知作者' }}
              </p>

              <div class="mt-3 flex flex-wrap items-center gap-2 text-[11px]">
                <span class="rounded-full bg-surface-muted px-2 py-0.5 text-ink/55">
                  {{ groupName }}
                </span>
                <span class="rounded-full bg-surface-muted px-2 py-0.5 uppercase text-ink/55">
                  {{ book.format }}
                </span>
                <span v-if="book.isFavorite" class="rounded-full bg-accent/10 px-2 py-0.5 text-accent">
                  已收藏
                </span>
              </div>

              <div class="mt-4 flex flex-wrap gap-2">
                <button
                  type="button"
                  class="rounded-md bg-accent px-3 py-1.5 text-xs font-medium text-on-accent transition hover:opacity-90"
                  @click="openReader"
                >
                  继续阅读
                </button>
                <button
                  type="button"
                  class="rounded-md border border-line px-3 py-1.5 text-xs text-ink/60 transition hover:bg-surface-muted hover:text-ink"
                  @click="openDetailPage"
                >
                  编辑详情
                </button>
                <button
                  type="button"
                  class="rounded-md border border-line px-3 py-1.5 text-xs text-ink/60 transition hover:bg-surface-muted hover:text-ink disabled:cursor-not-allowed disabled:opacity-50"
                  :disabled="exporting"
                  @click="exportOriginal"
                >
                  {{ exporting ? '导出中…' : '导出原文件' }}
                </button>
                <button
                  type="button"
                  class="rounded-md border border-danger-border px-3 py-1.5 text-xs text-danger transition hover:bg-danger-soft"
                  @click="confirmingDelete = true"
                >
                  删除
                </button>
              </div>

              <p v-if="actionError" class="mt-3 text-xs text-danger">
                {{ actionError }}
              </p>
            </div>
          </div>

          <div
            v-if="confirmingDelete"
            class="mt-4 flex flex-wrap items-center justify-between gap-3 rounded-lg border border-danger-border bg-danger-soft px-3 py-2 text-xs text-danger"
          >
            <span>确定删除《{{ book.title }}》？文件也会从资料库清理。</span>
            <div class="flex gap-2">
              <button
                type="button"
                class="rounded-md bg-danger px-3 py-1.5 text-xs text-canvas disabled:opacity-50"
                :disabled="deleting"
                @click="removeBook"
              >
                {{ deleting ? '删除中…' : '确认删除' }}
              </button>
              <button
                type="button"
                class="rounded-md border border-line px-3 py-1.5 text-xs text-ink/60"
                :disabled="deleting"
                @click="confirmingDelete = false"
              >
                取消
              </button>
            </div>
          </div>

          <dl class="mt-6 grid grid-cols-2 gap-x-6 gap-y-4 text-xs sm:grid-cols-3">
            <div>
              <dt class="text-ink/40">添加日期</dt>
              <dd class="mt-1 text-ink/70">{{ book.createdAt.slice(0, 10) }}</dd>
            </div>
            <div>
              <dt class="text-ink/40">文件大小</dt>
              <dd class="mt-1 text-ink/70">{{ fileSize > 0 ? formatBytes(fileSize) : '未知' }}</dd>
            </div>
            <div>
              <dt class="text-ink/40">阅读进度</dt>
              <dd class="mt-1 text-ink/70">{{ progressPercent }}%</dd>
            </div>
            <div>
              <dt class="text-ink/40">最近阅读</dt>
              <dd class="mt-1 text-ink/70">
                {{ progress?.lastReadAt ? progress.lastReadAt.slice(0, 10) : '未读' }}
              </dd>
            </div>
            <div>
              <dt class="text-ink/40">出版社</dt>
              <dd class="mt-1 text-ink/70">{{ book.publisher || '未知' }}</dd>
            </div>
            <div>
              <dt class="text-ink/40">语言</dt>
              <dd class="mt-1 text-ink/70">{{ book.language || '未知' }}</dd>
            </div>
          </dl>

          <div v-if="book.description" class="mt-6">
            <h4 class="text-xs text-ink/40">简介</h4>
            <p class="mt-2 whitespace-pre-wrap text-sm leading-6 text-ink/70">
              {{ book.description }}
            </p>
          </div>
        </template>
      </div>
    </section>
  </div>
</template>
