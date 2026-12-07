<script setup lang="ts">
defineProps<{
  enabled: boolean
  mode: 'epub' | 'text' | 'pdf' | null
  rulerTop: number
  rulerHeight: number
  dimOpacity: number
  transitionEnabled: boolean
  companion: boolean
  chromeVisible: boolean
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
        class="pointer-events-none absolute inset-x-0 top-0 z-[12]"
        :style="{
          height: `${rulerTop}px`,
          backgroundColor: 'var(--ripple-canvas)',
          opacity: 1 - dimOpacity,
          transition: transitionEnabled ? 'height 180ms ease, opacity 180ms ease' : undefined,
        }"
        aria-hidden="true"
      ></div>
      <div
        class="pointer-events-none absolute inset-x-0 bottom-0 z-[12]"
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
      class="pointer-events-none absolute inset-x-0 z-[13]"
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

  <div class="absolute left-1/2 top-0 z-40 -translate-x-1/2">
    <button
      v-if="!chromeVisible && !chromePinned"
      data-ruler-reveal
      type="button"
      class="rounded-b-md border border-t-0 border-line bg-canvas/90 px-3 py-1 text-[11px] text-ink/60 shadow-sm backdrop-blur transition hover:bg-surface-muted hover:text-ink"
      @click="emit('reveal', 0)"
    >
      工具栏
    </button>
  </div>
</template>
