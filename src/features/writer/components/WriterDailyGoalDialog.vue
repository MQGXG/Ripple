<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'

import {
  MAX_WRITER_DAILY_GOAL,
  MIN_WRITER_DAILY_GOAL,
  normalizeWriterDailyGoal,
} from '@/features/writer/composables/useWriterDailyGoal'

const props = defineProps<{
  open: boolean
  initialGoal: number
}>()

const emit = defineEmits<{
  save: [value: number]
  close: []
}>()

const value = ref<string | number>('')
const input = ref<HTMLInputElement | null>(null)

const text = computed(() => String(value.value))
const parsed = computed(() => Number(text.value))
const canSave = computed(
  () => text.value.trim() !== '' && Number.isFinite(parsed.value) && parsed.value > 0,
)

watch(
  () => props.open,
  (open) => {
    if (!open) return

    value.value = String(props.initialGoal)
    void nextTick(() => {
      input.value?.focus()
      input.value?.select()
    })
  },
  { immediate: true },
)

function confirm() {
  if (!canSave.value) return
  emit('save', normalizeWriterDailyGoal(parsed.value))
}
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      class="fixed inset-0 z-[70] flex items-center justify-center bg-canvas/70 px-6 backdrop-blur-sm"
      data-daily-goal-dialog
      @click.self="emit('close')"
    >
      <section
        class="w-[min(380px,calc(100vw-48px))] overflow-hidden rounded-lg border border-line bg-surface shadow-xl"
        role="dialog"
        aria-modal="true"
        aria-label="设置每日码字计划"
      >
        <header class="border-b border-line px-5 py-3">
          <h2 class="text-sm font-semibold text-ink">设置每日码字计划</h2>
        </header>

        <div class="px-5 py-4">
          <input
            ref="input"
            v-model="value"
            type="number"
            :min="MIN_WRITER_DAILY_GOAL"
            :max="MAX_WRITER_DAILY_GOAL"
            step="100"
            class="w-full rounded border border-line bg-canvas px-2 py-1.5 text-center text-sm tabular-nums text-ink outline-none focus:border-accent"
            aria-label="每日码字目标"
            @keydown.enter.prevent="confirm"
            @keydown.esc.prevent="emit('close')"
          />
          <p class="mt-2 text-[11px] text-ink/45">
            设置后用于统计今日计划达成情况，范围为
            {{ MIN_WRITER_DAILY_GOAL.toLocaleString('zh-CN') }}–{{
              MAX_WRITER_DAILY_GOAL.toLocaleString('zh-CN')
            }}
            字。
          </p>
        </div>

        <footer class="flex justify-end gap-2 border-t border-line px-5 py-3">
          <button
            type="button"
            class="rounded border border-line px-3 py-1.5 text-xs text-ink/70 transition hover:bg-surface-muted hover:text-ink"
            @click="emit('close')"
          >
            取消
          </button>
          <button
            type="button"
            class="rounded bg-accent px-3 py-1.5 text-xs font-medium text-on-accent transition hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50"
            :disabled="!canSave"
            @click="confirm"
          >
            保存
          </button>
        </footer>
      </section>
    </div>
  </Teleport>
</template>
