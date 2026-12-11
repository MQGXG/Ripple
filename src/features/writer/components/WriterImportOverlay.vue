<script setup lang="ts">
defineProps<{
  open: boolean
  status: string
}>()

const emit = defineEmits<{
  cancel: []
}>()
</script>

<template>
  <div
    v-if="open"
    class="fixed inset-0 z-40 flex items-center justify-center bg-canvas/40 backdrop-blur-[1px]"
  >
    <div class="min-w-52 rounded border border-line bg-surface px-4 py-3 text-center shadow">
      <p class="text-xs text-ink/60">{{ status }}</p>
      <button
        type="button"
        class="mt-2 rounded border border-line px-3 py-1 text-xs text-ink/60 transition hover:bg-surface-muted hover:text-ink"
        @click="emit('cancel')"
      >
        取消
      </button>
    </div>
  </div>
</template>
