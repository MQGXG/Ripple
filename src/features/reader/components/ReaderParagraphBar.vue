<script setup lang="ts">
import Button from '@/components/ui/Button.vue'

defineProps<{
  text: string
  index: number
  total: number
  loading: boolean
}>()

const emit = defineEmits<{
  prev: []
  next: []
  close: []
}>()
</script>

<template>
  <div
    class="chrome-scope fixed bottom-14 left-1/2 z-40 w-[min(680px,calc(100vw-2rem))] -translate-x-1/2 rounded-lg border border-line bg-canvas/95 shadow-lg backdrop-blur"
    data-paragraph-bar
    role="dialog"
    aria-label="段落模式"
    @pointerdown.stop
  >
    <div class="max-h-[36vh] overflow-y-auto px-4 py-3">
      <p v-if="loading" class="text-sm text-ink/50">加载中…</p>
      <p v-else class="whitespace-pre-wrap text-sm leading-7 text-ink">{{ text }}</p>
    </div>
    <div
      class="flex items-center justify-between gap-2 border-t border-line px-3 py-1.5 text-[11px] text-ink/50"
    >
      <span class="tabular-nums">{{ total > 0 ? index + 1 : 0 }} / {{ total }}</span>
      <div class="flex items-center gap-1">
        <Button variant="ghost" size="xs" @click="emit('prev')">上一段</Button>
        <Button variant="ghost" size="xs" @click="emit('next')">下一段</Button>
        <Button variant="ghost" size="xs" @click="emit('close')">退出</Button>
      </div>
    </div>
  </div>
</template>
