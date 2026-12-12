<script setup lang="ts">
defineProps<{
  label: string
  description?: string
  modelValue: boolean
  disabled?: boolean
}>()

const emit = defineEmits<{
  'update:modelValue': [value: boolean]
}>()
</script>

<template>
  <button
    type="button"
    role="switch"
    :aria-checked="modelValue"
    :disabled="disabled"
    class="flex w-full items-center justify-between gap-3 rounded-lg px-2 py-2 text-left transition hover:bg-surface-muted/70 disabled:cursor-not-allowed disabled:opacity-40"
    @click="emit('update:modelValue', !modelValue)"
  >
    <span class="min-w-0">
      <span class="block text-xs text-ink/70">{{ label }}</span>
      <span v-if="description" class="mt-0.5 block text-[11px] leading-5 text-ink/35">
        {{ description }}
      </span>
    </span>
    <span
      class="relative h-4 w-7 shrink-0 rounded-full transition-colors duration-200"
      :class="modelValue ? 'bg-accent' : 'bg-line'"
      aria-hidden="true"
    >
      <span
        class="absolute top-0.5 h-3 w-3 rounded-full bg-surface shadow-sm transition-all duration-200"
        :class="modelValue ? 'left-3.5' : 'left-0.5'"
      />
    </span>
  </button>
</template>
