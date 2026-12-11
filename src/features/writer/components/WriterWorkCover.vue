<script setup lang="ts">
import { computed } from 'vue'

import { libraryAssetUrl } from '@/services/ipc/assets'

const props = defineProps<{
  title: string
  author?: string | null
  coverPath?: string | null
  /** 首页等小尺寸封面：缩小竖排书名并隐藏品牌 / 作者，避免裁切。 */
  compact?: boolean
}>()

const coverUrl = computed(() =>
  props.coverPath ? libraryAssetUrl(props.coverPath) : null,
)

const displayTitle = computed(() => {
  const characters = Array.from(props.title.trim() || '未命名作品')
  const limit = props.compact ? 7 : 14

  if (characters.length <= limit) return characters.join('')

  return `${characters.slice(0, limit - 1).join('')}…`
})
</script>

<template>
  <div class="relative h-full w-full overflow-hidden bg-surface-muted">
    <img
      v-if="coverUrl"
      :src="coverUrl"
      :alt="title"
      class="h-full w-full object-cover"
    />
    <span
      v-else
      class="writer-work-cover flex h-full flex-col justify-between"
      :class="compact ? 'p-2' : 'p-3'"
    >
      <span v-if="!compact" class="text-[9px] tracking-[0.32em] text-ink/30">RIPPLE</span>
      <span class="flex flex-1 items-center justify-center">
        <span
          class="writer-work-cover-title"
          :class="{ 'writer-work-cover-title--compact': compact }"
        >
          {{ displayTitle }}
        </span>
      </span>
      <span
        v-if="!compact"
        class="truncate text-right text-[10px] text-ink/40"
      >
        {{ author || '未署名' }}
      </span>
    </span>
  </div>
</template>
