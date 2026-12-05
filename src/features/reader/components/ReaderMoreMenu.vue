<script setup lang="ts">
import type { ReaderMoreMenuItem } from './readerMoreMenuTypes'

defineProps<{
  items: ReaderMoreMenuItem[]
}>()

const emit = defineEmits<{
  select: [item: ReaderMoreMenuItem]
  close: []
}>()
</script>

<template>
  <div class="absolute inset-0 z-30" @click="emit('close')">
    <div
      class="absolute right-3 top-12 w-60 overflow-hidden rounded-lg border border-line bg-canvas shadow-xl"
      role="menu"
      @click.stop
    >
      <button
        v-for="item in items"
        :key="item.id"
        type="button"
        class="flex w-full items-center gap-3 px-3 py-2 text-left text-xs transition hover:bg-surface-muted disabled:cursor-not-allowed disabled:opacity-40"
        role="menuitem"
        :disabled="item.disabled"
        @click="emit('select', item)"
      >
        <span class="w-3 text-accent">{{ item.active ? '✓' : '' }}</span>
        <span class="min-w-0 flex-1 truncate text-ink/75">{{ item.label }}</span>
        <span v-if="item.shortcut" class="shrink-0 text-[10px] tabular-nums text-ink/35">
          {{ item.shortcut }}
        </span>
      </button>
    </div>
  </div>
</template>
