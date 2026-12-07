<script setup lang="ts">
import type { WriterWorkGroup } from '@/types/app'

defineProps<{
  open: boolean
  groups: WriterWorkGroup[]
  currentGroupId?: string | null
  saving?: boolean
  error?: string | null
}>()

const emit = defineEmits<{
  close: []
  pick: [groupId: string | null]
  createGroup: []
}>()
</script>

<template>
  <div
    v-if="open"
    class="fixed inset-0 z-50 flex items-center justify-center bg-canvas/70 px-6 backdrop-blur-sm"
    @click.self="emit('close')"
  >
    <section
      class="w-full max-w-sm rounded-lg border border-line bg-surface p-6 shadow-xl"
      role="dialog"
      aria-modal="true"
      aria-label="移动到分组"
    >
      <header class="flex items-center justify-between">
        <h2 class="text-base font-semibold text-ink">移动到分组</h2>
        <button
          type="button"
          class="rounded px-1.5 text-xl leading-none text-ink/40 transition hover:bg-surface-muted hover:text-ink"
          title="关闭"
          @click="emit('close')"
        >
          ×
        </button>
      </header>

      <div class="mt-4 max-h-72 space-y-1 overflow-y-auto">
        <button
          type="button"
          class="flex w-full items-center justify-between rounded px-3 py-2 text-left text-sm transition"
          :class="
            currentGroupId == null
              ? 'bg-surface-muted text-ink'
              : 'text-ink/65 hover:bg-surface-muted hover:text-ink'
          "
          :disabled="saving"
          @click="emit('pick', null)"
        >
          <span>未分组</span>
          <span v-if="currentGroupId == null" class="text-xs text-accent">当前</span>
        </button>

        <button
          v-for="group in groups"
          :key="group.id"
          type="button"
          class="flex w-full items-center justify-between rounded px-3 py-2 text-left text-sm transition"
          :class="
            currentGroupId === group.id
              ? 'bg-surface-muted text-ink'
              : 'text-ink/65 hover:bg-surface-muted hover:text-ink'
          "
          :disabled="saving"
          @click="emit('pick', group.id)"
        >
          <span class="truncate">{{ group.name }}</span>
          <span v-if="currentGroupId === group.id" class="text-xs text-accent">当前</span>
        </button>
      </div>

      <p v-if="groups.length === 0" class="mt-3 text-xs text-ink/40">
        还没有分组，可以先新建一个。
      </p>

      <p v-if="error" class="mt-3 text-xs text-danger">{{ error }}</p>

      <footer class="mt-5 flex justify-between border-t border-line pt-4">
        <button
          type="button"
          class="rounded px-2 py-1 text-xs text-accent transition hover:bg-surface-muted"
          @click="emit('createGroup')"
        >
          ＋ 新建分组
        </button>
        <button
          type="button"
          class="rounded border border-line px-3 py-1.5 text-xs text-ink/60 transition hover:bg-surface-muted hover:text-ink"
          @click="emit('close')"
        >
          关闭
        </button>
      </footer>
    </section>
  </div>
</template>
