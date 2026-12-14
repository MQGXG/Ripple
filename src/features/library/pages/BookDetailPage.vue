<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue'
import { RouterLink, useRoute, useRouter } from 'vue-router'
import { notify } from '@/composables/useNotice'
import { useFileDropZone } from '@/composables/useFileDropZone'
import { open, save as saveFile } from '@/platform/dialog'
import {
  COVER_IMAGE_EXTENSIONS,
  COVER_IMAGE_UNSUPPORTED_MESSAGE,
  firstCoverImagePath,
} from '@/utils/coverImage'
import { toIpcError } from '@/services/ipc/invoke'
import {
  bookFileFilter,
  deleteBook,
  exportBookFile,
  getBookChapters,
  getBookDetail,
  getBookFiles,
  readableBookFile,
  updateBook,
} from '@/features/library/services/books'
import { clearBookCover, setBookCover } from '@/features/library/services/bookCovers'
import BookCover from '@/features/library/components/BookCover.vue'
import { formatBytes } from '@/utils/format'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import ErrorBanner from '@/components/ui/ErrorBanner.vue'
import Field from '@/components/ui/Field.vue'
import { buttonVariants } from '@/components/ui/buttonStyles'
import type { BookChapter, BookDetail, BookFile } from '@/types/app'

const route = useRoute()
const router = useRouter()
const bookId = computed(() => String(route.params.id ?? ''))
const book = ref<BookDetail | null>(null)
const files = ref<BookFile[]>([])
const chapters = ref<BookChapter[]>([])
const loading = ref(true)
const saving = ref(false)
const deleting = ref(false)
const coverBusy = ref(false)
const coverDropTarget = ref<HTMLElement | null>(null)
const confirmingDelete = ref(false)
const exporting = ref(false)
const error = ref<string | null>(null)

const { dragOver: coverDragOver } = useFileDropZone({
  target: coverDropTarget,
  enabled: () => !coverBusy.value && Boolean(book.value),
  onDrop: (paths) => void applyDroppedCover(paths),
})

const form = reactive({
  title: '',
  subtitle: '',
  authorsText: '',
  publisher: '',
  publishedAt: '',
  language: '',
  description: '',
  isFavorite: false,
})

function resetForm(detail: BookDetail) {
  form.title = detail.title
  form.subtitle = detail.subtitle ?? ''
  form.authorsText = detail.authors.join('、')
  form.publisher = detail.publisher ?? ''
  form.publishedAt = detail.publishedAt ?? ''
  form.language = detail.language ?? ''
  form.description = detail.description ?? ''
  form.isFavorite = detail.isFavorite
}

async function load() {
  loading.value = true
  error.value = null

  try {
    const [detail, loadedFiles, loadedChapters] = await Promise.all([
      getBookDetail(bookId.value),
      getBookFiles(bookId.value),
      getBookChapters(bookId.value),
    ])

    book.value = detail
    files.value = loadedFiles
    chapters.value = loadedChapters
    resetForm(detail)
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

function splitAuthors(value: string): string[] {
  return value
    .split(/[、,，/&]/)
    .map((author) => author.trim())
    .filter((author) => author.length > 0)
}

function optional(value: string): string | null {
  const trimmed = value.trim()
  return trimmed.length > 0 ? trimmed : null
}

async function save() {
  if (!book.value || saving.value) return

  saving.value = true
  error.value = null

  try {
    const detail = await updateBook({
      id: bookId.value,
      title: form.title,
      subtitle: optional(form.subtitle),
      authors: splitAuthors(form.authorsText),
      publisher: optional(form.publisher),
      publishedAt: optional(form.publishedAt),
      language: optional(form.language),
      description: optional(form.description),
      coverPath: book.value.coverPath,
      isFavorite: form.isFavorite,
    })

    book.value = detail
    resetForm(detail)
    notify.success('已保存')
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    saving.value = false
  }
}

async function applyCoverPath(path: string) {
  if (coverBusy.value) return

  coverBusy.value = true

  try {
    book.value = await setBookCover(bookId.value, path)
    notify.success('封面已更新')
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
    book.value = await clearBookCover(bookId.value)
    notify.success('封面已移除')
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
    error.value = '这本书没有可导出的文件'
    return
  }

  const format = file.fileFormat.toLowerCase()
  const path = await saveFile({
    defaultPath: file.originalFilename || `${current.title}.${format}`,
    filters: [bookFileFilter(format)],
  })

  if (!path) return

  exporting.value = true
  error.value = null

  try {
    const result = await exportBookFile(current.id, path)
    notify.success(`已导出到 ${result.path}`, { duration: 6000 })
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    exporting.value = false
  }
}

async function removeBook() {
  if (deleting.value) return

  deleting.value = true
  error.value = null

  try {
    await deleteBook(bookId.value)
    await router.push({ name: 'library' })
  } catch (cause) {
    error.value = toIpcError(cause).message
    deleting.value = false
    confirmingDelete.value = false
  }
}

onMounted(load)
</script>

<template>
  <section class="px-6 py-6 lg:px-10 lg:py-8">
    <header class="mb-6 flex items-start justify-between gap-6">
      <div class="min-w-0">
        <RouterLink to="/library" class="text-sm text-ink/50 transition hover:text-accent">
          ← 返回书库
        </RouterLink>
        <h1 class="mt-2 truncate text-3xl font-semibold">{{ book?.title ?? '书籍详情' }}</h1>
        <p v-if="book" class="mt-1 text-xs tracking-wide text-ink/40">
          {{ book.format.toUpperCase() }} · 导入于 {{ book.createdAt.slice(0, 10) }}
        </p>
      </div>

      <div v-if="book" class="flex shrink-0 items-center gap-2">
        <RouterLink
          :to="{ name: 'reader', params: { id: book.id } }"
          :class="buttonVariants('primary', 'md')"
        >
          阅读
        </RouterLink>
        <Button variant="secondary" :disabled="exporting" @click="exportOriginal">
          {{ exporting ? '导出中…' : '导出原文件' }}
        </Button>
        <Button variant="danger" :disabled="deleting" @click="confirmingDelete = true">
          删除
        </Button>
      </div>
    </header>

    <ErrorBanner :message="error" />

    <div
      v-if="confirmingDelete"
      class="mb-4 flex flex-wrap items-center justify-between gap-3 rounded-md border border-danger-border bg-danger-soft px-4 py-3 text-sm text-danger"
    >
      <span>确定删除《{{ book?.title }}》？书籍文件也会从资料库清理。</span>
      <div class="flex gap-2">
        <Button variant="danger" size="sm" :disabled="deleting" @click="removeBook">
          {{ deleting ? '删除中…' : '确认删除' }}
        </Button>
        <Button
          variant="secondary"
          size="sm"
          :disabled="deleting"
          @click="confirmingDelete = false"
        >
          取消
        </Button>
      </div>
    </div>

    <p v-if="loading" class="py-16 text-center text-sm text-ink/45">读取中…</p>

    <div v-else-if="book" class="space-y-4">
      <div class="grid gap-4 lg:grid-cols-[220px_1fr]">
        <Card>
          <div
            ref="coverDropTarget"
            data-file-drop-zone="cover"
            class="relative rounded-xl p-1 transition"
            :class="coverDragOver ? 'ring-2 ring-accent' : ''"
          >
            <BookCover
              :title="book.title"
              :format="book.format"
              :cover-path="book.coverPath"
              hide-meta
            />
            <div
              v-if="coverDragOver"
              class="pointer-events-none absolute inset-0 flex items-center justify-center rounded-xl border border-dashed border-accent bg-accent/10 px-2 text-center text-xs font-medium text-accent"
            >
              松开设为封面
            </div>
            <div class="mt-3 flex flex-wrap justify-center gap-2">
              <Button size="sm" :disabled="coverBusy" @click="changeCover">
                {{ coverBusy ? '处理中…' : book.coverPath ? '更换封面' : '选择封面' }}
              </Button>
              <Button
                v-if="book.coverPath"
                variant="secondary"
                size="sm"
                :disabled="coverBusy"
                @click="removeCover"
              >
                移除
              </Button>
            </div>
            <p class="mt-2 text-center text-xs text-ink/40">
              {{ book.coverPath ? '封面已关联' : '暂无封面' }}
            </p>
            <p class="mt-1 text-center text-[10px] text-ink/35">可拖入图片设封面</p>
          </div>
        </Card>

        <Card>
          <h2 class="mb-4 text-sm font-medium">元数据</h2>

          <div class="grid gap-4 md:grid-cols-2">
            <Field v-model="form.title" label="书名" />
            <Field v-model="form.subtitle" label="副标题" />
            <Field
              v-model="form.authorsText"
              label="作者（用、或逗号分隔）"
              class="md:col-span-2"
            />
            <Field v-model="form.publisher" label="出版社" />
            <Field v-model="form.publishedAt" label="出版时间" />
            <Field v-model="form.language" label="语言" />

            <label class="flex items-center gap-2 text-sm">
              <input v-model="form.isFavorite" type="checkbox" class="h-4 w-4 accent-accent" />
              <span class="text-ink/60">收藏</span>
            </label>

            <Field
              v-model="form.description"
              label="简介"
              textarea
              :rows="5"
              class="md:col-span-2"
            />
          </div>

          <div class="mt-4 flex justify-end">
            <Button :disabled="saving" @click="save">
              {{ saving ? '保存中…' : '保存元数据' }}
            </Button>
          </div>
        </Card>
      </div>

      <div class="grid gap-4 lg:grid-cols-2">
        <Card>
          <div class="flex items-center justify-between">
            <h2 class="text-sm font-medium">文件</h2>
            <span class="text-xs text-ink/40">{{ files.length }} 个</span>
          </div>
          <p v-if="files.length === 0" class="py-6 text-center text-sm text-ink/45">
            没有登记的文件。
          </p>
          <ul v-else class="mt-3 divide-y divide-line/60 text-sm">
            <li v-for="file in files" :key="file.id" class="py-2">
              <p class="break-all">{{ file.originalFilename }}</p>
              <p class="mt-1 text-xs text-ink/40">
                {{ file.fileFormat.toUpperCase() }} · {{ formatBytes(file.fileSize) }} ·
                {{ file.mimeType ?? '未知类型' }}
              </p>
            </li>
          </ul>
        </Card>

        <Card>
          <div class="flex items-center justify-between">
            <h2 class="text-sm font-medium">章节目录</h2>
            <span class="text-xs text-ink/40">{{ chapters.length }} 项</span>
          </div>
          <p v-if="chapters.length === 0" class="py-6 text-center text-sm text-ink/45">
            这本书没有目录信息。
          </p>
          <ul v-else class="mt-3 max-h-72 divide-y divide-line/60 overflow-y-auto text-sm">
            <li
              v-for="chapter in chapters"
              :key="chapter.id"
              class="py-2"
              :style="{
                paddingLeft: `${Math.min(4, chapter.title.length - chapter.title.trimStart().length) * 8}px`,
              }"
            >
              <span class="text-ink/75">{{ chapter.title }}</span>
              <span v-if="chapter.href" class="ml-2 text-xs text-ink/35">{{ chapter.href }}</span>
            </li>
          </ul>
        </Card>
      </div>
    </div>
  </section>
</template>
