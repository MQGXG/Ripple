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

const coverUrl = computed(() =>
  props.coverPath ? libraryAssetUrl(props.coverPath) : null,
)
</script>

<template>
  <article class="select-none">
    <div class="relative aspect-[3/4] overflow-hidden rounded-md border border-line bg-surface">
      <img
        v-if="coverUrl"
        :src="coverUrl"
        alt=""
        class="h-full w-full object-cover"
        draggable="false"
      />
      <span
        v-else
        class="writer-work-cover flex h-full flex-col justify-between bg-surface-muted p-3"
      >
        <span class="text-[9px] tracking-[0.28em] text-ink/30">
          {{ kind === 'group' ? 'GROUP' : 'RIPPLE' }}
        </span>
        <span class="flex flex-1 items-center justify-center">
          <span class="writer-work-cover-title">{{ title }}</span>
        </span>
        <span class="truncate text-right text-[10px] text-ink/40">
          {{ kind === 'group' ? '分组' : author || '未署名' }}
        </span>
      </span>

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
