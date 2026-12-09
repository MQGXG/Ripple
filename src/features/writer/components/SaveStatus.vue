<script setup lang="ts">
import type { SaveStatus } from '@/features/writer/composables/useWriterAutoSave'

defineProps<{
  status: SaveStatus
  label: string
  errorMessage?: string | null
  conflictRevision?: number | null
  /** 冲突时“复制为新文档 / 备忘录”的按钮文案。 */
  copyLabel?: string
}>()

const emit = defineEmits<{
  retry: []
  reload: []
  copy: []
}>()
</script>

<template>
  <div class="flex flex-wrap items-center gap-2 text-xs">
    <span
      class="inline-flex items-center gap-1.5"
      :class="{
        'text-ink/40': status === 'idle',
        'text-ink/55': status === 'dirty',
        'text-accent': status === 'saving' || status === 'saved',
        'text-danger': status === 'error' || status === 'conflict',
      }"
    >
      <span
        class="h-1.5 w-1.5 rounded-full"
        :class="{
          'bg-line': status === 'idle',
          'bg-accent/60': status === 'dirty',
          'bg-accent': status === 'saving' || status === 'saved',
          'bg-danger': status === 'error' || status === 'conflict',
        }"
      />
      {{ label }}
    </span>

    <button
      v-if="status === 'error'"
      type="button"
      class="rounded px-2 py-0.5 text-danger hover:bg-danger-soft"
      @click="emit('retry')"
    >
      重试
    </button>

    <template v-if="status === 'conflict'">
      <span class="text-danger">
        当前版本 {{ conflictRevision ?? '未知' }}，本地修改未覆盖远端
      </span>
      <button
        type="button"
        class="rounded px-2 py-0.5 text-accent hover:bg-surface-muted"
        @click="emit('reload')"
      >
        重新加载
      </button>
      <button
        type="button"
        class="rounded px-2 py-0.5 text-accent hover:bg-surface-muted"
        @click="emit('copy')"
      >
        {{ copyLabel ?? '复制为新文档' }}
      </button>
    </template>

    <span v-if="status === 'error' && errorMessage" class="text-danger/80">
      {{ errorMessage }}
    </span>
  </div>
</template>
