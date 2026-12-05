<script setup lang="ts">
withDefaults(defineProps<{ title: string; description?: string }>(), { description: '' })
</script>

<template>
  <div class="flex flex-col items-center justify-center px-6 py-10 text-center">
    <p class="text-base font-medium text-ink/60">{{ title }}</p>
    <p v-if="description" class="mt-2 max-w-md text-sm leading-relaxed text-ink/45">
      {{ description }}
    </p>
    <slot />
  </div>
</template>
