<script setup lang="ts">
defineProps<{ title: string; description?: string }>()
</script>

<template>
  <header class="mb-6 flex flex-wrap items-start justify-between gap-4 lg:mb-8 lg:gap-6">
    <div class="min-w-0">
      <h1 class="text-3xl font-semibold">{{ title }}</h1>
      <p v-if="description" class="mt-2 max-w-xl text-sm text-ink/60">{{ description }}</p>
      <slot name="meta" />
    </div>
    <div class="shrink-0">
      <slot name="actions" />
    </div>
  </header>
</template>
