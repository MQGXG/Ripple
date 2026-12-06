<script setup lang="ts">
import { computed, nextTick, onMounted, ref } from 'vue'
import type { RsvpWord } from '@/features/reader/services/rsvp'

const props = defineProps<{
  word: RsvpWord | null
  index: number
  total: number
  wpm: number
  paused: boolean
  loading: boolean
  label: string
}>()

const emit = defineEmits<{
  toggle: []
  slower: []
  faster: []
  prev: []
  next: []
  close: []
}>()

const root = ref<HTMLElement | null>(null)

const parts = computed(() => {
  if (!props.word) return { before: '', pivot: '', after: '' }

  const chars = Array.from(props.word.text)
  const pivot = Math.min(Math.max(0, props.word.pivot), Math.max(0, chars.length - 1))

  return {
    before: chars.slice(0, pivot).join(''),
    pivot: chars[pivot] ?? '',
    after: chars.slice(pivot + 1).join(''),
  }
})

const progress = computed(() =>
  props.total > 0 ? `${props.index + 1} / ${props.total}` : '0 / 0',
)

const progressPercent = computed(() =>
  props.total > 0 ? Math.min(100, Math.max(0, ((props.index + 1) / props.total) * 100)) : 0,
)

function onKeydown(event: KeyboardEvent): void {
  if (event.key === ' ' || event.key === 'Spacebar') {
    event.preventDefault()
    event.stopPropagation()
    emit('toggle')
    return
  }

  if (event.key === 'ArrowLeft') {
    event.preventDefault()
    event.stopPropagation()
    emit('prev')
    return
  }

  if (event.key === 'ArrowRight') {
    event.preventDefault()
    event.stopPropagation()
    emit('next')
    return
  }

  if (event.key === 'ArrowUp') {
    event.preventDefault()
    event.stopPropagation()
    emit('faster')
    return
  }

  if (event.key === 'ArrowDown') {
    event.preventDefault()
    event.stopPropagation()
    emit('slower')
    return
  }

  if (event.key === 'Escape') {
    event.preventDefault()
    event.stopPropagation()
    emit('close')
  }
}

onMounted(() => {
  void nextTick(() => root.value?.focus())
})
</script>

<template>
  <div
    ref="root"
    class="fixed inset-0 z-50 flex flex-col bg-canvas text-ink outline-none"
    tabindex="0"
    role="dialog"
    aria-modal="true"
    aria-label="快读模式"
    @keydown="onKeydown"
  >
    <header class="flex items-center justify-between gap-3 border-b border-line px-5 py-3">
      <span class="min-w-0 truncate text-xs text-ink/50">{{ label }}</span>
      <span class="shrink-0 text-xs tabular-nums text-ink/45">{{ progress }}</span>
      <button
        type="button"
        class="rounded px-2 py-1 text-xs text-ink/50 transition hover:bg-surface-muted hover:text-ink"
        @click="emit('close')"
      >
        退出
      </button>
    </header>

    <div class="flex flex-1 flex-col items-center justify-center px-6">
      <div class="grid w-full max-w-3xl grid-cols-[1fr_auto_1fr] items-baseline gap-0">
        <span class="truncate text-right text-4xl font-semibold text-ink/75 sm:text-5xl">
          {{ parts.before }}
        </span>
        <span class="px-0.5 text-4xl font-semibold text-accent sm:text-5xl">
          {{ parts.pivot }}
        </span>
        <span class="truncate text-left text-4xl font-semibold text-ink/75 sm:text-5xl">
          {{ parts.after }}
        </span>
      </div>

      <p v-if="loading" class="mt-8 text-xs text-ink/40">加载中…</p>
      <p v-else-if="paused" class="mt-8 text-xs text-ink/40">已暂停</p>
      <p v-else class="mt-8 text-[11px] text-ink/30">
        空格暂停 · ←/→ 跳词 · ↑/↓ 调速 · Esc 退出
      </p>

      <div class="mt-8 h-1 w-full max-w-3xl overflow-hidden rounded-full bg-surface-muted">
        <div
          class="h-full rounded-full bg-accent transition-[width] duration-150"
          :style="{ width: `${progressPercent}%` }"
        ></div>
      </div>
    </div>

    <footer class="border-t border-line px-5 py-3">
      <div class="mx-auto flex max-w-3xl items-center justify-between gap-3">
        <div class="flex items-center gap-1">
          <button
            type="button"
            class="h-8 w-8 rounded-full text-ink/60 transition hover:bg-surface-muted hover:text-ink"
            aria-label="减速"
            @click="emit('slower')"
          >
            −
          </button>
          <span class="w-20 text-center text-sm tabular-nums text-ink/70">{{ wpm }} WPM</span>
          <button
            type="button"
            class="h-8 w-8 rounded-full text-ink/60 transition hover:bg-surface-muted hover:text-ink"
            aria-label="加速"
            @click="emit('faster')"
          >
            +
          </button>
        </div>

        <div class="flex items-center gap-2">
          <button
            type="button"
            class="rounded-md px-2 py-1 text-xs text-ink/60 transition hover:bg-surface-muted hover:text-ink"
            @click="emit('prev')"
          >
            « 10
          </button>
          <button
            type="button"
            class="rounded-md bg-accent px-4 py-1.5 text-sm font-medium text-on-accent transition hover:opacity-90"
            @click="emit('toggle')"
          >
            {{ paused ? '继续' : '暂停' }}
          </button>
          <button
            type="button"
            class="rounded-md px-2 py-1 text-xs text-ink/60 transition hover:bg-surface-muted hover:text-ink"
            @click="emit('next')"
          >
            10 »
          </button>
        </div>
      </div>
    </footer>
  </div>
</template>
