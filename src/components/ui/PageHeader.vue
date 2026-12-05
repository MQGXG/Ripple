<script setup lang="ts">
defineProps<{ eyebrow: string; title: string; description?: string }>()
</script>

<template>
  <header class="mb-8 flex items-start justify-between gap-6">
    <div>
      <p class="text-xs tracking-[0.2em] text-accent/80">{{ eyebrow }}</p>
      <h1 class="mt-2 text-3xl font-semibold">{{ title }}</h1>
      <p v-if="description" class="mt-2 max-w-xl text-sm text-ink/60">{{ description }}</p>
      <slot name="meta" />
    </div>
    <div class="shrink-0">
      <slot name="actions" />
    </div>
  </header>
</template>
