<script setup lang="ts">
defineProps<{
  paused: boolean
  speed: number
}>()

const emit = defineEmits<{
  toggle: []
  slower: []
  faster: []
  stop: []
}>()
</script>

<template>
  <div
    class="chrome-scope fixed bottom-14 left-1/2 z-40 flex -translate-x-1/2 items-center gap-1 rounded-full border border-line bg-canvas/95 px-2 py-1 text-xs text-ink shadow-lg backdrop-blur"
    data-auto-scroll-bar
    role="toolbar"
    aria-label="自动滚动控制"
    @pointerdown.stop
  >
    <button
      type="button"
      class="rounded-full px-2 py-1 text-ink/70 transition hover:bg-surface-muted hover:text-ink"
      @click="emit('toggle')"
    >
      {{ paused ? '继续' : '暂停' }}
    </button>
    <span class="h-4 w-px bg-line"></span>
    <button
      type="button"
      class="h-6 w-6 rounded-full text-ink/60 transition hover:bg-surface-muted hover:text-ink"
      aria-label="减速"
      @click="emit('slower')"
    >
      −
    </button>
    <span class="w-9 text-center tabular-nums text-ink/60">{{ speed.toFixed(1) }}×</span>
    <button
      type="button"
      class="h-6 w-6 rounded-full text-ink/60 transition hover:bg-surface-muted hover:text-ink"
      aria-label="加速"
      @click="emit('faster')"
    >
      +
    </button>
    <span class="h-4 w-px bg-line"></span>
    <button
      type="button"
      class="rounded-full px-2 py-1 text-ink/50 transition hover:bg-surface-muted hover:text-ink"
      @click="emit('stop')"
    >
      退出
    </button>
  </div>
</template>
