<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue'
import { RouterLink, useRoute, useRouter } from 'vue-router'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand, toIpcError } from '@/services/ipc/invoke'
import { BookChapterListSchema, BookDetailSchema, BookFileListSchema } from '@/services/ipc/schemas'
import { formatBytes } from '@/utils/format'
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
const confirmingDelete = ref(false)
const error = ref<string | null>(null)
const notice = ref<string | null>(null)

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
    const [rawBook, rawFiles, rawChapters] = await Promise.all([
      invokeCommand<unknown>(Commands.booksGet, { id: bookId.value }),
      invokeCommand<unknown>(Commands.booksGetFiles, { id: bookId.value }),
      invokeCommand<unknown>(Commands.booksGetChapters, { id: bookId.value }),
    ])

    const detail = BookDetailSchema.parse(rawBook)
    book.value = detail
    files.value = BookFileListSchema.parse(rawFiles)
    chapters.value = BookChapterListSchema.parse(rawChapters)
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
  notice.value = null

  try {
    const raw = await invokeCommand<unknown>(Commands.booksUpdate, {
      input: {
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
      },
    })

    const detail = BookDetailSchema.parse(raw)
    book.value = detail
    resetForm(detail)
    notice.value = '已保存'
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    saving.value = false
  }
}

async function removeBook() {
  if (deleting.value) return

  deleting.value = true
  error.value = null

  try {
    await invokeCommand<void>(Commands.booksDelete, { id: bookId.value })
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
  <section class="px-10 py-8">
    <header class="mb-6 flex items-start justify-between gap-6">
      <div class="min-w-0">
        <RouterLink to="/library" class="text-sm text-ink/50 transition hover:text-teal">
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
          class="rounded-md bg-teal px-4 py-2 text-sm font-medium text-ivory transition hover:opacity-90"
        >
          阅读
        </RouterLink>
        <button
          type="button"
          class="rounded-md border border-red-200 px-4 py-2 text-sm text-red-700 transition hover:bg-red-50"
          :disabled="deleting"
          @click="confirmingDelete = true"
        >
          删除
        </button>
      </div>
    </header>

    <p
      v-if="error"
      class="mb-4 rounded-md border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700"
    >
      {{ error }}
    </p>
    <p
      v-if="notice"
      class="mb-4 rounded-md border border-teal/30 bg-mist/50 px-4 py-3 text-sm text-teal"
    >
      {{ notice }}
    </p>

    <div
      v-if="confirmingDelete"
      class="mb-4 flex flex-wrap items-center justify-between gap-3 rounded-md border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700"
    >
      <span>确定删除《{{ book?.title }}》？书籍文件也会从资料库清理。</span>
      <div class="flex gap-2">
        <button
          type="button"
          class="rounded border border-red-300 px-3 py-1 transition hover:bg-red-100 disabled:opacity-50"
          :disabled="deleting"
          @click="removeBook"
        >
          {{ deleting ? '删除中…' : '确认删除' }}
        </button>
        <button
          type="button"
          class="rounded border border-stone/60 px-3 py-1 text-ink/60 transition hover:bg-mist"
          :disabled="deleting"
          @click="confirmingDelete = false"
        >
          取消
        </button>
      </div>
    </div>

    <p v-if="loading" class="py-16 text-center text-sm text-ink/45">读取中…</p>

    <div v-else-if="book" class="space-y-4">
      <div class="grid gap-4 lg:grid-cols-[220px_1fr]">
        <div class="rounded-lg border border-stone/60 bg-white/60 p-5">
          <div
            class="flex aspect-[3/4] items-center justify-center rounded-md bg-mist/70 text-4xl font-medium text-ink/30"
          >
            {{ book.title.slice(0, 1) }}
          </div>
          <p class="mt-3 text-center text-xs text-ink/40">
            {{ book.coverPath ? '已关联封面' : '暂无封面' }}
          </p>
        </div>

        <div class="rounded-lg border border-stone/60 bg-white/60 p-5">
          <h2 class="mb-4 text-sm font-medium">元数据</h2>

          <div class="grid gap-4 md:grid-cols-2">
            <label class="block text-sm">
              <span class="text-ink/50">书名</span>
              <input
                v-model="form.title"
                class="mt-1 w-full rounded border border-stone/60 bg-white/70 px-3 py-2 outline-none focus:border-teal"
              />
            </label>
            <label class="block text-sm">
              <span class="text-ink/50">副标题</span>
              <input
                v-model="form.subtitle"
                class="mt-1 w-full rounded border border-stone/60 bg-white/70 px-3 py-2 outline-none focus:border-teal"
              />
            </label>
            <label class="block text-sm md:col-span-2">
              <span class="text-ink/50">作者（用、或逗号分隔）</span>
              <input
                v-model="form.authorsText"
                class="mt-1 w-full rounded border border-stone/60 bg-white/70 px-3 py-2 outline-none focus:border-teal"
              />
            </label>
            <label class="block text-sm">
              <span class="text-ink/50">出版社</span>
              <input
                v-model="form.publisher"
                class="mt-1 w-full rounded border border-stone/60 bg-white/70 px-3 py-2 outline-none focus:border-teal"
              />
            </label>
            <label class="block text-sm">
              <span class="text-ink/50">出版时间</span>
              <input
                v-model="form.publishedAt"
                class="mt-1 w-full rounded border border-stone/60 bg-white/70 px-3 py-2 outline-none focus:border-teal"
              />
            </label>
            <label class="block text-sm">
              <span class="text-ink/50">语言</span>
              <input
                v-model="form.language"
                class="mt-1 w-full rounded border border-stone/60 bg-white/70 px-3 py-2 outline-none focus:border-teal"
              />
            </label>
            <label class="flex items-center gap-2 text-sm">
              <input v-model="form.isFavorite" type="checkbox" class="h-4 w-4 accent-teal" />
              <span class="text-ink/60">收藏</span>
            </label>
            <label class="block text-sm md:col-span-2">
              <span class="text-ink/50">简介</span>
              <textarea
                v-model="form.description"
                rows="5"
                class="mt-1 w-full rounded border border-stone/60 bg-white/70 px-3 py-2 outline-none focus:border-teal"
              ></textarea>
            </label>
          </div>

          <div class="mt-4 flex justify-end">
            <button
              type="button"
              class="rounded-md bg-teal px-4 py-2 text-sm font-medium text-ivory transition hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50"
              :disabled="saving"
              @click="save"
            >
              {{ saving ? '保存中…' : '保存元数据' }}
            </button>
          </div>
        </div>
      </div>

      <div class="grid gap-4 lg:grid-cols-2">
        <div class="rounded-lg border border-stone/60 bg-white/60 p-5">
          <div class="flex items-center justify-between">
            <h2 class="text-sm font-medium">文件</h2>
            <span class="text-xs text-ink/40">{{ files.length }} 个</span>
          </div>
          <p v-if="files.length === 0" class="py-6 text-center text-sm text-ink/45">
            没有登记的文件。
          </p>
          <ul v-else class="mt-3 divide-y divide-stone/40 text-sm">
            <li v-for="file in files" :key="file.id" class="py-2">
              <p class="break-all">{{ file.originalFilename }}</p>
              <p class="mt-1 text-xs text-ink/40">
                {{ file.fileFormat.toUpperCase() }} · {{ formatBytes(file.fileSize) }} ·
                {{ file.mimeType ?? '未知类型' }}
              </p>
            </li>
          </ul>
        </div>

        <div class="rounded-lg border border-stone/60 bg-white/60 p-5">
          <div class="flex items-center justify-between">
            <h2 class="text-sm font-medium">章节目录</h2>
            <span class="text-xs text-ink/40">{{ chapters.length }} 项</span>
          </div>
          <p v-if="chapters.length === 0" class="py-6 text-center text-sm text-ink/45">
            这本书没有目录信息。
          </p>
          <ul v-else class="mt-3 max-h-72 divide-y divide-stone/40 overflow-y-auto text-sm">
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
        </div>
      </div>
    </div>
  </section>
</template>
