<script setup lang="ts">
defineProps<{
  name: 'minimize' | 'maximize' | 'restore' | 'close'
}>()
</script>

<template>
  <svg
    viewBox="0 0 16 16"
    fill="none"
    stroke="currentColor"
    stroke-width="1.1"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
    class="h-3 w-3 shrink-0"
  >
    <template v-if="name === 'minimize'">
      <path d="M3.5 8h9" />
    </template>
    <template v-else-if="name === 'maximize'">
      <rect x="3.5" y="3.5" width="9" height="9" rx="1" />
    </template>
    <template v-else-if="name === 'restore'">
      <rect x="2.75" y="5.25" width="8" height="8" rx="1" />
      <path d="M5.25 5.25V4a1 1 0 0 1 1-1h5.75a1 1 0 0 1 1 1v5.75a1 1 0 0 1-1 1H10.75" />
    </template>
    <template v-else>
      <path d="m4.5 4.5 7 7" />
      <path d="m11.5 4.5-7 7" />
    </template>
  </svg>
</template>
