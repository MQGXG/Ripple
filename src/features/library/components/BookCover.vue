<script setup lang="ts">
import { computed } from 'vue'

const props = defineProps<{
  title: string
  format: string
  progress?: number
}>()

const tones = ['bg-mist', 'bg-stone/40', 'bg-teal/10', 'bg-ink/5']

const tone = computed(() => {
  const hash = Array.from(props.title).reduce(
    (total, character) => total + character.charCodeAt(0),
    0,
  )
  return tones[hash % tones.length]
})
const vertical = computed(() => /[\u3400-\u9fff]/.test(props.title))
const percent = computed(() => Math.round((props.progress ?? 0) * 100))
const initial = computed(() => Array.from(props.title.trim())[0]?.toUpperCase() ?? '?')
const shortTitle = computed(() => Array.from(props.title).slice(0, 14).join(''))
</script>

<template>
  <div class="flex min-w-0 flex-col gap-2">
    <div
      class="relative flex aspect-[3/4] items-center justify-center overflow-hidden rounded-md border border-stone/60 p-3"
      :class="tone"
    >
      <span
        class="absolute right-2 top-2 rounded bg-ivory/70 px-1 text-[10px] uppercase tracking-wide text-ink/40"
      >
        {{ format }}
      </span>

      <span
        v-if="vertical"
        class="text-center text-sm font-medium leading-5 text-ink/70"
        style="writing-mode: vertical-rl"
      >
        {{ shortTitle }}
      </span>
      <span v-else class="text-4xl font-medium text-ink/25">{{ initial }}</span>

      <div v-if="progress !== undefined" class="absolute inset-x-2 bottom-2">
        <div class="h-1 overflow-hidden rounded-full bg-ivory/60">
          <div class="h-full rounded-full bg-teal/60" :style="{ width: `${percent}%` }"></div>
        </div>
      </div>
    </div>

    <div class="min-w-0">
      <p class="truncate text-xs text-ink/60">{{ title }}</p>
      <p v-if="progress !== undefined" class="text-[11px] text-ink/35">{{ percent }}%</p>
    </div>
  </div>
</template>
