<script setup lang="ts">
withDefaults(defineProps<{ padded?: boolean }>(), { padded: true })
</script>

<template>
  <div class="rounded-lg border border-line bg-surface/60" :class="padded ? 'p-5' : ''">
    <slot />
  </div>
</template>
