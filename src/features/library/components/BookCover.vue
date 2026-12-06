<script setup lang="ts">
import { computed } from 'vue'
import { libraryAssetUrl } from '@/services/ipc/assets'

const props = defineProps<{
  title: string
  format: string
  progress?: number
  coverPath?: string | null
  hideMeta?: boolean
}>()

const tones = ['bg-surface-muted', 'bg-line/60', 'bg-accent/15', 'bg-ink/10']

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
const coverSrc = computed(() =>
  props.coverPath ? libraryAssetUrl(props.coverPath) : null,
)
</script>

<template>
  <div class="flex min-w-0 flex-col gap-2">
    <div
      class="relative flex aspect-[3/4] items-center justify-center overflow-hidden rounded-md border border-line p-3"
      :class="tone"
    >
      <span
        class="absolute right-2 top-2 z-10 rounded bg-canvas/70 px-1 text-[10px] uppercase tracking-wide text-ink/40"
      >
        {{ format }}
      </span>

      <img
        v-if="coverSrc"
        :src="coverSrc"
        :alt="title"
        class="absolute inset-0 h-full w-full object-cover"
      />
      <span
        v-else-if="vertical"
        class="text-center text-sm font-medium leading-5 text-ink/70"
        style="writing-mode: vertical-rl"
      >
        {{ shortTitle }}
      </span>
      <span v-else class="text-4xl font-medium text-ink/25">{{ initial }}</span>

      <div v-if="progress !== undefined" class="absolute inset-x-2 bottom-2 z-10">
        <div class="h-1 overflow-hidden rounded-full bg-canvas/60">
          <div class="h-full rounded-full bg-accent/60" :style="{ width: `${percent}%` }"></div>
        </div>
      </div>
    </div>

    <div v-if="!hideMeta" class="min-w-0">
      <p class="truncate text-xs text-ink/60">{{ title }}</p>
      <p v-if="progress !== undefined" class="text-[11px] text-ink/35">{{ percent }}%</p>
    </div>
  </div>
</template>
