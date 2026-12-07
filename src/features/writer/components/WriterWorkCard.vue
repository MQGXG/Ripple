<script setup lang="ts">
import { computed, ref } from 'vue'

import { libraryAssetUrl } from '@/services/ipc/assets'
import type { WriterWork } from '@/types/app'

const props = defineProps<{
  work: WriterWork
  deleted?: boolean
}>()

const emit = defineEmits<{
  open: [id: string]
  edit: [work: WriterWork]
  remove: [work: WriterWork]
  restore: [id: string]
}>()

const menuOpen = ref(false)

const coverUrl = computed(() =>
  props.work.coverPath ? libraryAssetUrl(props.work.coverPath) : null,
)

function formatCount(value: number): string {
  return value.toLocaleString('zh-CN')
}
</script>

<template>
  <article class="relative">
    <div
      class="group relative aspect-[3/4] overflow-hidden rounded-md border border-line bg-surface transition"
    >
      <button
        type="button"
        class="absolute inset-0 h-full w-full"
        :title="work.title"
        @click="emit('open', work.id)"
      >
        <img
          v-if="coverUrl"
          :src="coverUrl"
          :alt="work.title"
          class="h-full w-full object-cover"
        />
        <span v-else class="writer-work-cover flex h-full flex-col justify-between bg-surface-muted p-3">
          <span class="text-[9px] tracking-[0.32em] text-ink/30">RIPPLE</span>
          <span class="flex flex-1 items-center justify-center">
            <span class="writer-work-cover-title">{{ work.title }}</span>
          </span>
          <span class="truncate text-right text-[10px] text-ink/40">
            {{ work.author || '未署名' }}
          </span>
        </span>
        <span
          class="pointer-events-none absolute inset-0 rounded-md ring-1 ring-inset ring-transparent transition group-hover:ring-accent/40"
        />
      </button>

      <button
        v-if="!deleted"
        type="button"
        class="absolute right-1.5 top-1.5 z-20 flex h-6 w-6 items-center justify-center rounded bg-surface/80 text-sm text-ink/50 opacity-0 transition hover:bg-surface hover:text-ink group-hover:opacity-100 group-focus-within:opacity-100"
        title="作品操作"
        @click.stop="menuOpen = !menuOpen"
      >
        ⋯
      </button>

      <button
        v-if="menuOpen"
        type="button"
        class="fixed inset-0 z-10 cursor-default"
        aria-label="关闭菜单"
        @click="menuOpen = false"
      />
      <div
        v-if="menuOpen"
        class="absolute right-1.5 top-9 z-20 w-28 rounded-md border border-line bg-surface py-1 text-xs shadow-lg"
      >
        <button
          type="button"
          class="block w-full px-3 py-1.5 text-left text-ink/70 transition hover:bg-surface-muted hover:text-ink"
          @click="menuOpen = false; emit('edit', work)"
        >
          编辑信息
        </button>
        <button
          type="button"
          class="block w-full px-3 py-1.5 text-left text-danger/80 transition hover:bg-danger-soft hover:text-danger"
          @click="menuOpen = false; emit('remove', work)"
        >
          移入回收站
        </button>
      </div>
    </div>

    <button
      type="button"
      class="mt-2 block w-full text-center"
      :title="work.title"
      @click="emit('open', work.id)"
    >
      <span class="block truncate text-sm font-medium text-ink">{{ work.title }}</span>
      <span class="mt-0.5 block truncate text-xs text-ink/45">
        {{ work.author || '未署名' }}
      </span>
    </button>

    <p class="mt-1 text-center text-[10px] text-ink/35">
      卷 {{ work.volumeCount }} · 章 {{ work.chapterCount }} ·
      {{ formatCount(work.wordCount) }} 字
    </p>

    <div v-if="deleted" class="mt-1.5 flex justify-center">
      <button
        type="button"
        class="rounded px-2 py-0.5 text-xs text-accent transition hover:bg-surface-muted"
        @click="emit('restore', work.id)"
      >
        恢复
      </button>
    </div>
  </article>
</template>
