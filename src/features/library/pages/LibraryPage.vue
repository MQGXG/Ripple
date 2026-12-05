<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { RouterLink } from 'vue-router'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand, toIpcError } from '@/services/ipc/invoke'
import { BookSummaryListSchema } from '@/services/ipc/schemas'
import { useBookImport } from '@/features/library/composables/useBookImport'
import type { BookSummary } from '@/types/app'

const books = ref<BookSummary[]>([])
const loading = ref(false)
const loadError = ref<string | null>(null)

const { importing, importStage, error: importError, importBook } = useBookImport(load)

async function load() {
  loading.value = true
  loadError.value = null

  try {
    const rawBooks = await invokeCommand<unknown>(Commands.booksList)
    books.value = BookSummaryListSchema.parse(rawBooks)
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
        <p class="text-xs tracking-[0.2em] text-teal/80">LIBRARY</p>
        <h1 class="mt-2 text-3xl font-semibold">阅读 · 书库</h1>
        <p class="mt-2 max-w-xl text-sm text-ink/60">
          所有导入的书籍都在这里。封面、详情与阅读入口。
        </p>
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
      v-if="loadError || importError"
      class="mb-4 rounded-md border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700"
    >
      {{ loadError ?? importError }}
    </p>

    <div class="rounded-lg border border-stone/60 bg-white/60 p-5">
      <div class="flex items-center justify-between">
        <h2 class="text-sm font-medium">全部书籍</h2>
        <span class="text-xs text-ink/40">{{ books.length }} 本</span>
      </div>

      <p v-if="loading" class="py-10 text-center text-sm text-ink/45">读取中…</p>
      <p v-else-if="books.length === 0" class="py-12 text-center text-sm text-ink/45">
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
            <span class="text-ink/35">{{ book.format.toUpperCase() }}</span>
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
