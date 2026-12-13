<script setup lang="ts">
import Button from '@/components/ui/Button.vue'
import ReaderIcon from '@/features/reader/components/ReaderIcon.vue'
import { formatBytes } from '@/utils/format'

defineProps<{
  companion: boolean
  chromeVisible: boolean
  loading: boolean
  mode: 'epub' | 'text' | 'pdf' | null
  pdfPageInput: string
  pdfPageCount: number
  currentLabel: string
  textWordCount: number
  fileSize: number | null
  pdfZoomLabel: string
  percentLabel: string
  modeLabel: string
}>()

const emit = defineEmits<{
  'update:pdfPageInput': [value: string]
  prev: []
  next: []
  commitPage: []
  zoomIn: []
  zoomOut: []
  chromeEnter: []
  chromeLeave: []
  reveal: []
}>()

function updatePageInput(event: Event): void {
  emit('update:pdfPageInput', (event.target as HTMLInputElement).value)
}
</script>

<template>
  <footer
    class="chrome-scope absolute inset-x-0 bottom-0 z-30 flex items-center justify-between border-t border-line bg-canvas/95 text-[11px] text-ink/40 shadow-sm backdrop-blur transition-all duration-300"
    :class="[
      companion ? 'gap-2 px-2 py-1' : 'gap-4 px-4 py-1.5',
      companion || chromeVisible
        ? 'translate-y-0 opacity-100'
        : 'pointer-events-none translate-y-full opacity-0',
    ]"
    @mouseenter="emit('chromeEnter')"
    @mouseleave="emit('chromeLeave')"
    @focusin="emit('reveal')"
  >
    <span class="flex min-w-0 items-center gap-2">
      <Button
        variant="ghost"
        size="xs"
        :disabled="loading"
        title="上一页"
        aria-label="上一页"
        @click="emit('prev')"
      >
        <ReaderIcon name="chevron-left" />
      </Button>
      <span v-if="mode === 'pdf'" class="flex items-center gap-1 tabular-nums">
        第
        <input
          :value="pdfPageInput"
          type="text"
          inputmode="numeric"
          class="w-11 rounded border border-line bg-canvas px-1 py-0.5 text-center text-[11px] text-ink/70 focus:outline-none focus:ring-1 focus:ring-accent"
          aria-label="跳转页码"
          @input="updatePageInput"
          @keydown.enter.prevent="emit('commitPage')"
          @blur="emit('commitPage')"
        />
        / {{ pdfPageCount }} 页
      </span>
      <span v-else class="min-w-0 truncate">{{ currentLabel }}</span>
    </span>
    <span class="flex shrink-0 items-center gap-3 tabular-nums">
      <span v-if="!companion && mode === 'text'">{{ textWordCount.toLocaleString() }} 字</span>
      <span v-if="!companion && fileSize !== null">{{ formatBytes(fileSize) }}</span>
      <span v-if="!companion && mode === 'text'">UTF-8</span>
      <span v-if="!companion && mode === 'pdf'" class="flex items-center gap-1">
        <button
          type="button"
          class="rounded px-1.5 text-ink/45 transition hover:bg-surface-muted hover:text-ink"
          title="缩小 PDF"
          aria-label="缩小 PDF"
          @click="emit('zoomOut')"
        >
          <ReaderIcon name="minus" class="h-3.5 w-3.5" />
        </button>
        <span class="w-10 text-center">{{ pdfZoomLabel }}</span>
        <button
          type="button"
          class="rounded px-1.5 text-ink/45 transition hover:bg-surface-muted hover:text-ink"
          title="放大 PDF"
          aria-label="放大 PDF"
          @click="emit('zoomIn')"
        >
          <ReaderIcon name="plus" class="h-3.5 w-3.5" />
        </button>
      </span>
      <span>{{ percentLabel }}</span>
      <span v-if="!companion">{{ modeLabel }}</span>
      <Button
        variant="ghost"
        size="xs"
        :disabled="loading"
        title="下一页"
        aria-label="下一页"
        @click="emit('next')"
      >
        <ReaderIcon name="chevron-right" />
      </Button>
    </span>
  </footer>
</template>
