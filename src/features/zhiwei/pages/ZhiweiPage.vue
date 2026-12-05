<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { listExcerpts } from '@/features/reader/services/excerpts'
import { parseReaderLocator } from '@/features/reader/services/readerUtils'
import { toIpcError } from '@/services/ipc/invoke'
import type { Excerpt } from '@/types/app'

const router = useRouter()
const excerpts = ref<Excerpt[]>([])
const loading = ref(true)
const error = ref<string | null>(null)

async function load() {
  loading.value = true
  error.value = null

  try {
    excerpts.value = await listExcerpts(undefined, 100)
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

function canOpen(excerpt: Excerpt): boolean {
  return Boolean(excerpt.bookId && excerpt.locatorJson && parseReaderLocator(excerpt.locatorJson))
}

function openExcerpt(excerpt: Excerpt) {
  if (!excerpt.bookId || !excerpt.locatorJson || !canOpen(excerpt)) return

  void router.push({
    name: 'reader',
    params: { id: excerpt.bookId },
    query: { locator: excerpt.locatorJson },
  })
}

function sourceLabel(excerpt: Excerpt): string {
  const title = excerpt.bookTitle ?? '未知书籍'
  const format = excerpt.bookFormat?.toUpperCase()
  return format ? `${title} · ${format}` : title
}

function formatDate(value: string): string {
  return value.slice(0, 16).replace('T', ' ')
}

onMounted(() => {
  void load()
})
</script>

<template>
  <section class="mx-auto flex h-full max-w-3xl flex-col gap-5 overflow-y-auto px-6 py-8">
    <header class="flex items-end justify-between gap-4">
      <div>
        <p class="text-xs uppercase tracking-widest text-ink/35">知微</p>
        <h1 class="mt-1 text-2xl font-semibold">最近摘录</h1>
        <p class="mt-2 text-sm text-ink/50">把读到的细节留下来，随时回到原文。</p>
      </div>
      <span class="shrink-0 text-xs text-ink/35">共 {{ excerpts.length }} 条</span>
    </header>

    <p v-if="loading" class="py-12 text-center text-sm text-ink/40">正在读取摘录…</p>
    <p v-else-if="error" class="py-12 text-center text-sm text-danger">{{ error }}</p>

    <div
      v-else-if="excerpts.length === 0"
      class="rounded-lg border border-dashed border-line bg-surface/40 px-6 py-16 text-center"
    >
      <p class="text-sm text-ink/55">还没有摘录。</p>
      <p class="mt-2 text-xs text-ink/35">在阅读器里选中文字，点「摘录」即可保存到这里。</p>
    </div>

    <ul v-else class="space-y-3">
      <li
        v-for="excerpt in excerpts"
        :key="excerpt.id"
        class="rounded-lg border border-line bg-surface/60 p-4 shadow-sm"
      >
        <div class="flex items-start justify-between gap-3">
          <div class="min-w-0">
            <p class="text-[11px] uppercase tracking-wide text-ink/35">
              {{ sourceLabel(excerpt) }}
            </p>
            <p class="mt-2 whitespace-pre-wrap text-sm leading-6 text-ink/80">
              {{ excerpt.content }}
            </p>
            <p
              v-if="excerpt.note"
              class="mt-2 rounded bg-surface-muted/60 px-3 py-2 text-xs leading-5 text-ink/55"
            >
              {{ excerpt.note }}
            </p>
          </div>
          <span class="shrink-0 text-[11px] tabular-nums text-ink/35">
            {{ formatDate(excerpt.createdAt) }}
          </span>
        </div>

        <div class="mt-3 flex justify-end">
          <button
            type="button"
            class="rounded px-2 py-1 text-xs text-accent transition hover:bg-surface-muted disabled:cursor-not-allowed disabled:opacity-40"
            :disabled="!canOpen(excerpt)"
            @click="openExcerpt(excerpt)"
          >
            回到原文 →
          </button>
        </div>
      </li>
    </ul>
  </section>
</template>
