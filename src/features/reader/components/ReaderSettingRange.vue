<script setup lang="ts">
import { computed } from 'vue'

const props = defineProps<{
  label: string
  modelValue: number
  min: number
  max: number
  step: number
  valueText: string
  hint?: string
  ariaLabel?: string
}>()

const emit = defineEmits<{
  'update:modelValue': [value: number]
  change: [value: number]
}>()

const progress = computed(() => {
  const span = props.max - props.min

  if (span <= 0) return 0

  return Math.min(100, Math.max(0, ((props.modelValue - props.min) / span) * 100))
})

const rangeStyle = computed<Record<string, string>>(() => ({
  '--reader-range-progress': `${progress.value}%`,
}))

function onInput(event: Event) {
  const value = Number((event.target as HTMLInputElement).value)

  if (Number.isFinite(value)) {
    emit('update:modelValue', value)
  }
}

function onChange(event: Event) {
  const value = Number((event.target as HTMLInputElement).value)

  if (Number.isFinite(value)) {
    emit('change', value)
  }
}
</script>

<template>
  <div class="py-1.5">
    <div class="flex items-center justify-between gap-2">
      <span class="text-xs text-ink/65">{{ label }}</span>
      <span class="rounded bg-surface-muted px-1.5 py-0.5 text-[10px] tabular-nums text-ink/45">
        {{ valueText }}
      </span>
    </div>
    <input
      :value="modelValue"
      type="range"
      :min="min"
      :max="max"
      :step="step"
      :aria-label="ariaLabel ?? label"
      :style="rangeStyle"
      class="reader-range mt-2 w-full cursor-pointer"
      @input="onInput"
      @change="onChange"
    />
    <p v-if="hint" class="mt-1 text-[11px] leading-5 text-ink/35">{{ hint }}</p>
  </div>
</template>

<style scoped>
.reader-range {
  -webkit-appearance: none;
  appearance: none;
  height: 6px;
  border-radius: 9999px;
  outline: none;
  background: linear-gradient(
    to right,
    var(--ripple-accent) 0 var(--reader-range-progress, 0%),
    var(--ripple-border) var(--reader-range-progress, 0%) 100%
  );
}

.reader-range:focus-visible {
  box-shadow: var(--shadow-focus);
}

.reader-range::-webkit-slider-thumb {
  -webkit-appearance: none;
  appearance: none;
  width: 14px;
  height: 14px;
  border: 2px solid var(--ripple-canvas);
  border-radius: 9999px;
  background: var(--ripple-accent);
  box-shadow: var(--shadow-sm);
  cursor: pointer;
  transition: transform var(--duration-fast) var(--ease-out);
}

.reader-range::-webkit-slider-thumb:hover {
  transform: scale(1.1);
}

.reader-range::-moz-range-track {
  height: 6px;
  border-radius: 9999px;
  background: transparent;
}

.reader-range::-moz-range-thumb {
  width: 14px;
  height: 14px;
  border: 2px solid var(--ripple-canvas);
  border-radius: 9999px;
  background: var(--ripple-accent);
  box-shadow: var(--shadow-sm);
  cursor: pointer;
}
</style>
