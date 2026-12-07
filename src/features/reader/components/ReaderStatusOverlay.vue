<script setup lang="ts">
import { RouterLink } from 'vue-router'

defineProps<{
  loading: boolean
  error: string | null
}>()
</script>

<template>
  <div
    v-if="loading"
    class="absolute inset-0 flex items-center justify-center bg-canvas/85 text-sm text-ink/50"
  >
    正在打开…
  </div>

  <div
    v-if="error"
    class="absolute inset-0 flex flex-col items-center justify-center gap-3 bg-canvas/95 px-8 text-center"
  >
    <p class="text-sm text-danger">{{ error }}</p>
    <RouterLink to="/library" class="text-sm text-accent underline">返回书库</RouterLink>
  </div>
</template>
