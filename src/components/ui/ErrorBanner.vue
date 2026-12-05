<script setup lang="ts">
defineProps<{ message: string | null }>()
</script>

<template>
  <p
    v-if="message"
    class="mb-4 rounded-md border border-danger-border bg-danger-soft px-4 py-3 text-sm text-danger"
  >
    {{ message }}
  </p>
</template>
