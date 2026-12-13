<script setup lang="ts">
import { nextTick, onMounted, ref } from 'vue'
import type { ReaderSearchMatch } from '@/features/reader/services/readerTypes'

const props = defineProps<{
  query: string
  matches: ReaderSearchMatch[]
  activeIndex: number
  busy: boolean
  error?: string | null
}>()

const emit = defineEmits<{
  'update:query': [value: string]
  select: [index: number]
  next: []
  prev: []
  close: []
}>()

const inputRef = ref<HTMLInputElement | null>(null)

function onInput(event: Event) {
  emit('update:query', (event.target as HTMLInputElement).value)
}

function onEnter(event: KeyboardEvent) {
  event.preventDefault()

  if (event.shiftKey) {
    emit('prev')
  } else {
    emit('next')
  }
}

onMounted(() => {
  void nextTick(() => inputRef.value?.focus())
})
</script>

<template>
  <section
    class="chrome-scope absolute left-1/2 top-14 z-40 flex w-[min(28rem,calc(100%-2rem))] -translate-x-1/2 flex-col overflow-hidden rounded-lg border border-line bg-canvas shadow-xl"
    aria-label="阅读器搜索"
  >
    <header class="flex items-center gap-2 border-b border-line px-3 py-2">
      <input
        ref="inputRef"
        :value="props.query"
        type="search"
        class="min-w-0 flex-1 rounded border border-line bg-surface-muted/40 px-2 py-1 text-xs text-ink placeholder:text-ink/35 focus:outline-none focus:ring-1 focus:ring-accent"
        placeholder="搜索本书内容"
        aria-label="搜索关键词"
        @input="onInput"
        @keydown.enter="onEnter"
        @keydown.esc.prevent="emit('close')"
      />
      <span class="shrink-0 text-[11px] tabular-nums text-ink/40">
        {{ busy ? '搜索中…' : matches.length ? `${activeIndex + 1}/${matches.length}` : '' }}
      </span>
      <button
        type="button"
        class="shrink-0 rounded px-1.5 text-sm text-ink/40 transition hover:bg-surface-muted hover:text-ink"
        aria-label="关闭搜索"
        @click="emit('close')"
      >
        ×
      </button>
    </header>

    <div v-if="busy && matches.length === 0" class="px-3 py-6 text-center text-xs text-ink/40">
      正在搜索…
    </div>
    <p v-else-if="error" class="px-3 py-6 text-center text-xs text-danger">{{ error }}</p>
    <p
      v-else-if="query.trim().length > 0 && matches.length === 0"
      class="px-3 py-6 text-center text-xs text-ink/40"
    >
      没有找到匹配内容。
    </p>
    <ul v-else-if="matches.length > 0" class="max-h-64 overflow-y-auto p-1">
      <li v-for="(match, index) in matches" :key="match.id">
        <button
          type="button"
          class="w-full rounded px-2 py-1.5 text-left transition"
          :class="
            index === activeIndex
              ? 'bg-accent/10 text-accent'
              : 'text-ink/75 hover:bg-surface-muted hover:text-ink'
          "
          @click="emit('select', index)"
        >
          <span class="block truncate text-[11px] text-ink/40">{{ match.label }}</span>
          <span class="line-clamp-2 text-xs leading-5">{{ match.snippet }}</span>
        </button>
      </li>
    </ul>

    <footer
      class="flex items-center justify-between gap-2 border-t border-line px-3 py-1.5 text-[11px] text-ink/40"
    >
      <span class="truncate">Enter 下一个 · Shift+Enter 上一个</span>
      <span class="flex shrink-0 items-center gap-1">
        <button
          type="button"
          class="rounded px-1.5 py-0.5 transition hover:bg-surface-muted hover:text-ink disabled:opacity-40"
          :disabled="matches.length === 0"
          aria-label="上一个匹配"
          @click="emit('prev')"
        >
          上一个
        </button>
        <button
          type="button"
          class="rounded px-1.5 py-0.5 transition hover:bg-surface-muted hover:text-ink disabled:opacity-40"
          :disabled="matches.length === 0"
          aria-label="下一个匹配"
          @click="emit('next')"
        >
          下一个
        </button>
      </span>
    </footer>
  </section>
</template>
