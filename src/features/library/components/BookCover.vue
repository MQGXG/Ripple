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

const clothIndex = computed(() => {
  const hash = Array.from(props.title).reduce(
    (total, character) => total + character.charCodeAt(0),
    0,
  )
  return hash % 4
})
const vertical = computed(() => /[\u3400-\u9fff]/.test(props.title))
const percent = computed(() => Math.round((props.progress ?? 0) * 100))
const initial = computed(() => Array.from(props.title.trim())[0]?.toUpperCase() ?? '?')
const shortTitle = computed(() => {
  const characters = Array.from(props.title)
  return characters.length > 8 ? `${characters.slice(0, 7).join('')}…` : characters.join('')
})
const coverSrc = computed(() => (props.coverPath ? libraryAssetUrl(props.coverPath) : null))
</script>

<template>
  <div class="flex min-w-0 flex-col gap-2">
    <div class="book" :data-tone="clothIndex">
      <div class="book__body">
        <div class="book__spine">
          <span class="book__spine-label">{{ format }}</span>
        </div>

        <div class="book__face" :class="{ 'book__face--printed': !coverSrc }">
          <img
            v-if="coverSrc"
            :src="coverSrc"
            :alt="title"
            loading="lazy"
            decoding="async"
            class="book__face-image"
          />
          <span v-else class="book__ticket">
            <span class="book__title" :class="{ 'book__title--latin': !vertical }">
              {{ vertical ? shortTitle : initial }}
            </span>
          </span>
        </div>

        <div class="book__pages">
          <div
            v-if="progress !== undefined"
            class="book__read"
            :style="{ height: `${percent}%` }"
          ></div>
        </div>
      </div>
    </div>

    <div v-if="!hideMeta" class="min-w-0">
      <p class="truncate text-xs text-ink/60">{{ title }}</p>
      <p v-if="progress !== undefined" class="ui-numeric text-[11px] text-ink/35">{{ percent }}%</p>
    </div>
  </div>
</template>
