<script setup lang="ts">
import { computed } from 'vue'

import { libraryAssetUrl } from '@/services/ipc/assets'

const props = defineProps<{
  kind: 'work' | 'group'
  title: string
  author?: string | null
  coverPath?: string | null
  hidden?: boolean
}>()

const coverUrl = computed(() => (props.coverPath ? libraryAssetUrl(props.coverPath) : null))
const clothIndex = computed(() => {
  const hash = Array.from(props.title).reduce(
    (total, character) => total + character.charCodeAt(0),
    0,
  )
  return hash % 4
})
const vertical = computed(() => /[\u3400-\u9fff]/.test(props.title))
const initial = computed(() => Array.from(props.title.trim())[0]?.toUpperCase() ?? '?')
const shortTitle = computed(() => {
  const characters = Array.from(props.title)
  return characters.length > 8 ? `${characters.slice(0, 7).join('')}…` : characters.join('')
})
</script>

<template>
  <article class="select-none [contain-intrinsic-size:auto_340px] [content-visibility:auto]">
    <div class="book" :data-tone="clothIndex">
      <div class="book__body">
        <div class="book__spine">
          <span class="book__spine-label">{{ kind === 'group' ? 'GROUP' : 'RIPPLE' }}</span>
        </div>

        <div class="book__face" :class="{ 'book__face--printed': !coverUrl }">
          <img
            v-if="coverUrl"
            :src="coverUrl"
            alt=""
            loading="lazy"
            decoding="async"
            class="book__face-image"
            draggable="false"
          />
          <template v-else>
            <span class="book__ticket">
              <span class="book__title" :class="{ 'book__title--latin': !vertical }">
                {{ vertical ? shortTitle : initial }}
              </span>
            </span>
            <span class="book__byline">{{ kind === 'group' ? '分组' : author || '未署名' }}</span>
          </template>
        </div>

        <div class="book__pages"></div>
      </div>

      <span
        v-if="hidden"
        class="absolute left-1.5 top-1.5 rounded bg-surface/85 px-1.5 py-0.5 text-[10px] text-ink/50"
      >
        已隐藏
      </span>
    </div>

    <p class="mt-2 truncate text-center text-sm font-medium text-ink">{{ title }}</p>
    <p class="mt-0.5 truncate text-center text-xs text-ink/45">
      {{ kind === 'group' ? '分组' : author || '未署名' }}
    </p>
  </article>
</template>
