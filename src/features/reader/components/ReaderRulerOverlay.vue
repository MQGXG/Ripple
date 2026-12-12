<script setup lang="ts">
defineProps<{
  enabled: boolean
  mode: 'epub' | 'text' | 'pdf' | null
  rulerTop: number
  rulerHeight: number
  dimOpacity: number
  transitionEnabled: boolean
  companion: boolean
  chromePinned: boolean
}>()

const emit = defineEmits<{
  reveal: [delay?: number]
}>()
</script>

<template>
  <template v-if="enabled">
    <template v-if="mode !== 'text'">
      <div
        class="pointer-events-none absolute inset-x-0 top-0 z-12"
        :style="{
          height: `${rulerTop}px`,
          backgroundColor: 'var(--ripple-canvas)',
          opacity: 1 - dimOpacity,
          transition: transitionEnabled ? 'height 180ms ease, opacity 180ms ease' : undefined,
        }"
        aria-hidden="true"
      ></div>
      <div
        class="pointer-events-none absolute inset-x-0 bottom-0 z-12"
        :style="{
          top: `${rulerTop + rulerHeight}px`,
          backgroundColor: 'var(--ripple-canvas)',
          opacity: 1 - dimOpacity,
          transition: transitionEnabled ? 'top 180ms ease, opacity 180ms ease' : undefined,
        }"
        aria-hidden="true"
      ></div>
    </template>
    <div
      data-reader-ruler
      class="pointer-events-none absolute inset-x-0 z-13"
      :class="mode === 'text' ? '' : 'border-y border-line/40'"
      :style="{
        top: `${rulerTop}px`,
        height: `${rulerHeight}px`,
        transition: transitionEnabled ? 'top 180ms ease' : undefined,
      }"
      aria-hidden="true"
    ></div>
  </template>

  <div
    v-if="!companion && !chromePinned"
    data-ruler-hotspot
    class="absolute inset-x-0 top-0 z-20 h-3"
    aria-hidden="true"
    @mouseenter="emit('reveal', 1200)"
  ></div>
</template>
