<script setup lang="ts">
withDefaults(
  defineProps<{
    /** left：挂在左侧栏右边缘；right：挂在右侧栏左边缘。 */
    side: 'left' | 'right'
    width: number
    min: number
    max: number
    label?: string
  }>(),
  { label: '调整侧栏宽度' },
)

const emit = defineEmits<{
  start: [event: PointerEvent]
  nudge: [direction: -1 | 1]
}>()

function onKeydown(event: KeyboardEvent): void {
  if (event.key === 'ArrowLeft') {
    event.preventDefault()
    emit('nudge', -1)
  } else if (event.key === 'ArrowRight') {
    event.preventDefault()
    emit('nudge', 1)
  }
}
</script>

<template>
  <div
    role="separator"
    aria-orientation="vertical"
    tabindex="0"
    :aria-label="label"
    :aria-valuenow="Math.round(width)"
    :aria-valuemin="min"
    :aria-valuemax="max"
    class="absolute inset-y-0 z-30 w-1.5 cursor-col-resize touch-none select-none transition-colors hover:bg-accent/30 focus-visible:bg-accent/40 focus-visible:outline-none"
    :class="side === 'left' ? 'right-0' : 'left-0'"
    @pointerdown="emit('start', $event)"
    @keydown="onKeydown"
  />
</template>
