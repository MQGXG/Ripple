<script setup lang="ts">
const emit = defineEmits<{ create: [] }>()
</script>

<template>
  <div class="flex flex-1 flex-col items-center justify-center px-8 text-center">
    <svg
      viewBox="0 0 48 48"
      fill="none"
      stroke="currentColor"
      stroke-width="1.2"
      class="h-16 w-16 text-ink/10"
      aria-hidden="true"
    >
      <rect x="12" y="6" width="24" height="36" rx="2" />
      <path d="M18 16h12M18 22h12M18 28h8" />
    </svg>
    <p class="mt-4 text-sm text-ink/35">请新建或选择目录中的章节进行编辑</p>
    <button
      type="button"
      class="mt-3 rounded px-2 py-1 text-xs text-accent transition hover:bg-surface-muted"
      @click="emit('create')"
    >
      新建章节
    </button>
  </div>
</template>
