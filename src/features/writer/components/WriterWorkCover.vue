<script setup lang="ts">
import { computed } from 'vue'

import { libraryAssetUrl } from '@/services/ipc/assets'

const props = defineProps<{
  title: string
  author?: string | null
  coverPath?: string | null
  /** 首页等小尺寸封面：缩小竖排书名并隐藏书脊字样 / 作者，避免裁切。 */
  compact?: boolean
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

const displayTitle = computed(() => {
  const characters = Array.from(props.title.trim() || '未命名作品')
  const limit = props.compact ? 7 : 8

  if (characters.length <= limit) return characters.join('')

  return `${characters.slice(0, limit - 1).join('')}…`
})
</script>

<template>
  <div class="book" :data-tone="clothIndex">
    <div class="book__body">
      <div class="book__spine">
        <span v-if="!compact" class="book__spine-label">RIPPLE</span>
      </div>

      <div class="book__face" :class="{ 'book__face--printed': !coverUrl }">
        <img
          v-if="coverUrl"
          :src="coverUrl"
          :alt="title"
          loading="lazy"
          decoding="async"
          draggable="false"
          class="book__face-image"
        />
        <template v-else>
          <span class="book__ticket">
            <span class="book__title" :class="{ 'book__title--latin': !vertical }">
              {{ vertical ? displayTitle : initial }}
            </span>
          </span>
          <span v-if="!compact" class="book__byline">{{ author || '未署名' }}</span>
        </template>
      </div>

      <div class="book__pages"></div>
    </div>
  </div>
</template>
