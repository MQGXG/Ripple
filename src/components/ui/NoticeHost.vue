<script setup lang="ts">
import { computed } from 'vue'

import { notices, notify, type NoticeKind } from '@/composables/useNotice'

const props = withDefaults(defineProps<{ topOffset?: number }>(), { topOffset: 44 })

const visible = computed(() => notices.value)

function dotClass(kind: NoticeKind): string {
  if (kind === 'error') return 'bg-danger'
  if (kind === 'success') return 'bg-accent'
  return 'bg-ink/40'
}

function borderClass(kind: NoticeKind): string {
  return kind === 'error' ? 'border-danger-border' : 'border-line'
}

function role(kind: NoticeKind): 'alert' | 'status' {
  return kind === 'error' ? 'alert' : 'status'
}
</script>

<template>
  <div
    class="pointer-events-none fixed inset-x-0 z-[80] flex flex-col items-center gap-2 px-4"
    :style="{ top: `${props.topOffset}px` }"
  >
    <TransitionGroup name="notice" tag="div" class="flex w-full flex-col items-center gap-2">
      <div
        v-for="item in visible"
        :key="item.id"
        class="pointer-events-auto flex w-full max-w-[420px] items-start gap-2 rounded-lg border bg-canvas/95 px-3.5 py-2 text-xs text-ink shadow-lg"
        :class="borderClass(item.kind)"
        :role="role(item.kind)"
        :aria-live="item.kind === 'error' ? 'assertive' : 'polite'"
        @mouseenter="notify.pause(item.id)"
        @mouseleave="notify.resume(item.id)"
      >
        <span
          class="mt-1.5 h-1.5 w-1.5 shrink-0 rounded-full"
          :class="dotClass(item.kind)"
          aria-hidden="true"
        ></span>
        <span class="min-w-0 flex-1 whitespace-pre-wrap break-words leading-relaxed">
          {{ item.message }}
        </span>
        <button
          type="button"
          class="shrink-0 rounded p-0.5 text-ink/35 transition hover:bg-surface-muted hover:text-ink"
          title="关闭提示"
          aria-label="关闭提示"
          @click="notify.dismiss(item.id)"
        >
          ×
        </button>
      </div>
    </TransitionGroup>
  </div>
</template>

<style scoped>
.notice-enter-active,
.notice-leave-active {
  transition:
    opacity var(--duration-base) var(--ease-out),
    transform var(--duration-base) var(--ease-out);
}

.notice-enter-from,
.notice-leave-to {
  opacity: 0;
  transform: translateY(-4px);
}

@media (prefers-reduced-motion: reduce) {
  .notice-enter-active,
  .notice-leave-active {
    transition: none;
  }
}
</style>
