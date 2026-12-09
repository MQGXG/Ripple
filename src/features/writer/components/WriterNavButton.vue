<script setup lang="ts">
import WriterNavIcon from '@/features/writer/components/WriterNavIcon.vue'

withDefaults(
  defineProps<{
    icon:
      | 'back'
      | 'toc'
      | 'search'
      | 'find'
      | 'history'
      | 'font'
      | 'tidy'
      | 'more'
      | 'trash'
      | 'folder-move'
      | 'format'
    label: string
    title?: string
    active?: boolean
    danger?: boolean
  }>(),
  {
    title: undefined,
    active: undefined,
    danger: false,
  },
)

defineEmits<{
  click: []
}>()
</script>

<template>
  <button
    type="button"
    :title="title ?? label"
    :aria-label="title ?? label"
    :aria-pressed="active"
    class="flex h-9 min-w-10 shrink-0 flex-col items-center justify-center gap-0.5 rounded-md px-1 transition focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/40"
    :class="
      danger
        ? 'text-danger/75 hover:bg-danger-soft hover:text-danger'
        : active
          ? 'bg-surface-muted text-ink'
          : 'text-ink/55 hover:bg-surface-muted hover:text-ink'
    "
    @click="$emit('click')"
  >
    <WriterNavIcon :name="icon" />
    <span class="max-w-20 truncate text-[10px] leading-none">{{ label }}</span>
  </button>
</template>
