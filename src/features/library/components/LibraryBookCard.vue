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
</script>

<template>
  <article
    class="group relative flex min-w-0 flex-col rounded-xl border border-line bg-surface p-3 shadow-sm transition hover:border-accent/35 hover:shadow-lg [contain-intrinsic-size:auto_300px] [content-visibility:auto]"
  >
    <button type="button" class="min-w-0 text-left" @click="emit('open')">
      <BookCover
        :title="book.title"
        :format="book.format"
        :progress="book.progressPercent"
        :cover-path="book.coverPath"
        hide-meta
      />
      <div class="mt-3 min-w-0">
        <h3 class="line-clamp-2 text-sm font-medium leading-5 text-ink">
          {{ book.title }}
        </h3>
        <p class="mt-1 truncate text-xs text-ink/45">
          {{ book.authors.length > 0 ? book.authors.join(' / ') : '未知作者' }}
        </p>
        <div class="mt-2 flex items-center gap-1.5">
          <span
            class="truncate rounded-full bg-surface-muted px-2 py-0.5 text-[10px] text-ink/50"
          >
            {{ groupName }}
          </span>
          <span
            v-if="book.isFavorite"
            class="shrink-0 rounded-full bg-accent/10 px-2 py-0.5 text-[10px] text-accent"
          >
            收藏
          </span>
        </div>
      </div>
    </button>

    <button
      type="button"
      class="absolute right-2 top-2 z-20 flex h-7 w-7 items-center justify-center rounded-full bg-canvas/85 text-ink/50 opacity-0 shadow-sm backdrop-blur transition hover:bg-surface-muted hover:text-ink group-hover:opacity-100"
      aria-label="书籍操作"
      @click.stop="emit('menu', $event)"
    >
      <svg viewBox="0 0 24 24" fill="currentColor" class="h-4 w-4" aria-hidden="true">
        <circle cx="5" cy="12" r="1.7" />
        <circle cx="12" cy="12" r="1.7" />
        <circle cx="19" cy="12" r="1.7" />
      </svg>
    </button>

    <button
      type="button"
      class="absolute bottom-3 right-3 z-20 rounded-md px-2 py-1 text-[11px] text-accent opacity-0 transition hover:bg-accent/10 group-hover:opacity-100"
      @click.stop="emit('read')"
    >
      阅读
    </button>
  </article>
</template>
