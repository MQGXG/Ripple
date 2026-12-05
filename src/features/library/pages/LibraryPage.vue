<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { RouterLink } from 'vue-router'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand, toIpcError } from '@/services/ipc/invoke'
import { BookSummaryListSchema } from '@/services/ipc/schemas'
import { useBookImport } from '@/features/library/composables/useBookImport'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import EmptyState from '@/components/ui/EmptyState.vue'
import ErrorBanner from '@/components/ui/ErrorBanner.vue'
import PageHeader from '@/components/ui/PageHeader.vue'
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
    <PageHeader
      eyebrow="LIBRARY"
      title="阅读 · 书库"
      description="所有导入的书籍都在这里。封面、详情与阅读入口。"
    >
      <template #actions>
        <Button :disabled="importing" @click="importBook">
          {{ importing ? '导入中…' : '导入书籍' }}
        </Button>
      </template>
      <template #meta>
        <p v-if="importStage" class="mt-2 text-sm text-accent">{{ importStage }}</p>
      </template>
    </PageHeader>

    <ErrorBanner :message="loadError ?? importError" />

    <Card>
      <div class="flex items-center justify-between">
        <h2 class="text-sm font-medium">全部书籍</h2>
        <span class="text-xs text-ink/40">{{ books.length }} 本</span>
      </div>

      <p v-if="loading" class="py-10 text-center text-sm text-ink/45">读取中…</p>
      <EmptyState v-else-if="books.length === 0" title="这里还很空。导入第一本书，澜自会起。" />
      <ul v-else class="mt-3 divide-y divide-line/60">
        <li
          v-for="book in books"
          :key="book.id"
          class="flex items-center justify-between gap-3 py-2 text-sm"
        >
          <RouterLink
            :to="{ name: 'reader', params: { id: book.id } }"
            class="min-w-0 flex-1 truncate transition hover:text-accent"
          >
            {{ book.title }}
          </RouterLink>
          <div class="flex shrink-0 items-center gap-3 text-xs">
            <span class="text-ink/35">{{ book.format.toUpperCase() }}</span>
            <span v-if="book.isFavorite" class="text-accent">已收藏</span>
            <RouterLink
              :to="{ name: 'book-detail', params: { id: book.id } }"
              class="text-ink/40 transition hover:text-accent"
            >
              详情
            </RouterLink>
            <RouterLink
              :to="{ name: 'reader', params: { id: book.id } }"
              class="text-ink/40 transition hover:text-accent"
            >
              阅读
            </RouterLink>
          </div>
        </li>
      </ul>
    </Card>
  </section>
</template>
