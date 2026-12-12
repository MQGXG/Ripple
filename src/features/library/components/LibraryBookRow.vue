<script setup lang="ts">
import BookCover from '@/features/library/components/BookCover.vue'
import type { BookSummary } from '@/types/app'

defineProps<{
  book: BookSummary
  groupName: string
}>()

const emit = defineEmits<{
  open: []
  read: []
  menu: [event: MouseEvent]
}>()

function formatDate(value: string | null): string {
  if (!value) return '未读'
  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return '未读'

  return date.toLocaleDateString('zh-CN', {
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
  })
}
</script>

<template>
  <article
    class="group flex items-center gap-4 rounded-xl border border-line bg-surface px-4 py-3 shadow-sm transition hover:border-accent/35 hover:bg-surface-muted/30 [contain-intrinsic-size:auto_88px] [content-visibility:auto]"
  >
    <button type="button" class="h-16 w-12 shrink-0" @click="emit('open')">
      <BookCover
        :title="book.title"
        :format="book.format"
        :progress="book.progressPercent"
        :cover-path="book.coverPath"
        hide-meta
      />
    </button>

    <button type="button" class="min-w-0 flex-1 text-left" @click="emit('open')">
      <p class="truncate text-sm font-medium text-ink">{{ book.title }}</p>
      <p class="mt-1 truncate text-xs text-ink/45">
        {{ book.authors.length > 0 ? book.authors.join(' / ') : '未知作者' }}
        <span class="mx-1 text-ink/20">·</span>
        {{ groupName }}
      </p>
    </button>

    <div class="hidden shrink-0 items-center gap-4 text-xs text-ink/40 sm:flex">
      <span class="w-14 tabular-nums">{{ Math.round(book.progressPercent * 100) }}%</span>
      <span class="w-24 text-right">{{ formatDate(book.lastReadAt ?? book.updatedAt) }}</span>
    </div>

    <button
      type="button"
      class="shrink-0 rounded-md px-2 py-1 text-xs text-accent transition hover:bg-accent/10"
      @click="emit('read')"
    >
      阅读
    </button>
    <button
      type="button"
      class="flex h-7 w-7 shrink-0 items-center justify-center rounded-full text-ink/45 transition hover:bg-surface-muted hover:text-ink"
      aria-label="书籍操作"
      @click="emit('menu', $event)"
    >
      <svg viewBox="0 0 24 24" fill="currentColor" class="h-4 w-4" aria-hidden="true">
        <circle cx="5" cy="12" r="1.7" />
        <circle cx="12" cy="12" r="1.7" />
        <circle cx="19" cy="12" r="1.7" />
      </svg>
    </button>
  </article>
</template>
