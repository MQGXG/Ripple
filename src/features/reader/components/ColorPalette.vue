<script setup lang="ts">
import { termColors, termColorVar, type TermColor } from '@/theme/termColors'

defineProps<{
  modelValue: TermColor | string
}>()

const emit = defineEmits<{
  'update:modelValue': [value: TermColor]
}>()
</script>

<template>
  <div class="flex flex-wrap items-center gap-1.5" role="radiogroup" aria-label="上色颜色">
    <button
      v-for="color in termColors"
      :key="color.key"
      type="button"
      role="radio"
      :aria-checked="modelValue === color.key"
      :aria-label="color.label"
      :title="color.label"
      class="h-6 w-6 rounded-full border transition hover:scale-110"
      :class="modelValue === color.key ? 'border-ink/60 ring-2 ring-accent/40' : 'border-line'"
      :style="{ backgroundColor: `var(${termColorVar(color.key)})` }"
      @click="emit('update:modelValue', color.key)"
    ></button>
  </div>
</template>
