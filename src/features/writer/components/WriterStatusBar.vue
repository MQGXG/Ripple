<script setup lang="ts">
import type { SaveStatus as SaveState } from '@/features/writer/composables/useWriterAutoSave'
import SaveStatus from '@/features/writer/components/SaveStatus.vue'

defineProps<{
  wordCount: number
  totalWordCount: number | null
  saveStatus: SaveState
  saveLabel: string
  errorMessage?: string | null
  conflictRevision?: number | null
  focusMode: boolean
  typewriterMode: boolean
  typographyOpen: boolean
  showTime?: boolean
  currentTime?: string
  showSpeed?: boolean
  typedWords?: number
  speed?: number
  elapsed?: string
}>()

const emit = defineEmits<{
  retry: []
  reload: []
  copy: []
  toggleFocus: []
  toggleTypewriter: []
  toggleTypography: []
}>()

function toggleClass(active: boolean): string {
  return active
    ? 'bg-surface-muted text-ink'
    : 'text-ink/55 hover:bg-surface-muted hover:text-ink'
}

function formatCount(value: number): string {
  return value.toLocaleString('zh-CN')
}
</script>

<template>
  <footer
    class="flex min-h-8 shrink-0 flex-wrap items-center justify-between gap-x-4 gap-y-1 border-t border-line bg-sidebar px-4 py-1 text-[11px] text-ink/55"
  >
    <div class="flex min-w-0 flex-wrap items-center gap-3">
      <SaveStatus
        :status="saveStatus"
        :label="saveLabel"
        :error-message="errorMessage"
        :conflict-revision="conflictRevision"
        @retry="emit('retry')"
        @reload="emit('reload')"
        @copy="emit('copy')"
      />

      <span class="hidden h-3 w-px bg-line sm:block" />

      <span class="hidden items-center gap-1 sm:flex">
        本章
        <strong class="font-medium text-ink/70">{{ formatCount(wordCount) }}</strong>
        字
      </span>
      <span v-if="totalWordCount !== null" class="flex items-center gap-1">
        全书
        <strong class="font-medium text-ink/70">{{ formatCount(totalWordCount) }}</strong>
        字
      </span>

      <template v-if="showSpeed">
        <span class="hidden h-3 w-px bg-line sm:block" />
        <span class="hidden items-center gap-1 sm:flex">
          码字
          <strong class="font-medium text-ink/70">{{ formatCount(typedWords ?? 0) }}</strong>
          字
        </span>
        <span class="hidden items-center gap-1 md:flex">
          速度
          <strong class="font-medium text-ink/70">{{ formatCount(speed ?? 0) }}</strong>
          字/时
        </span>
        <span class="hidden items-center gap-1 lg:flex">
          时长
          <strong class="font-medium text-ink/70">{{ elapsed ?? '0:00:00' }}</strong>
        </span>
      </template>
    </div>

    <div class="flex shrink-0 items-center gap-3">
      <span v-if="showTime" class="hidden text-ink/40 sm:inline">{{ currentTime }}</span>
      <button
        v-if="!focusMode"
        type="button"
        class="rounded px-2 py-0.5 transition"
        :class="toggleClass(typographyOpen)"
        title="排版与视图设置"
        @click="emit('toggleTypography')"
      >
        排版
      </button>
      <button
        type="button"
        class="rounded px-2 py-0.5 transition"
        :class="toggleClass(typewriterMode)"
        title="打字机模式：保持光标在屏幕中部"
        @click="emit('toggleTypewriter')"
      >
        打字机
      </button>
      <button
        type="button"
        class="rounded px-2 py-0.5 transition"
        :class="toggleClass(focusMode)"
        title="专注模式：隐藏侧栏与工具栏，按 Esc 退出"
        @click="emit('toggleFocus')"
      >
        专注
      </button>
    </div>
  </footer>
</template>
