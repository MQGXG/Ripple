<script setup lang="ts">
import { computed } from 'vue'

import type { SaveStatus as SaveState } from '@/features/writer/composables/useWriterAutoSave'
import SaveStatus from '@/features/writer/components/SaveStatus.vue'

const props = defineProps<{
  wordCount: number
  totalWordCount: number | null
  saveStatus: SaveState
  saveLabel: string
  errorMessage?: string | null
  conflictRevision?: number | null
  focusMode: boolean
  typewriterMode: boolean
  showTime?: boolean
  currentTime?: string
  showSpeed?: boolean
  typedWords?: number
  speed?: number
  elapsed?: string
  todayWords?: number
  dailyGoal?: number
  sensitiveEnabled?: boolean
  sensitiveCount?: number
}>()

const emit = defineEmits<{
  retry: []
  reload: []
  copy: []
  toggleFocus: []
  toggleTypewriter: []
  openDailyGoal: []
  openSensitiveWords: []
}>()

const dailyGoalPercent = computed(() => {
  const goal = props.dailyGoal ?? 0
  if (goal <= 0) return 0
  return Math.min(100, Math.round(((props.todayWords ?? 0) / goal) * 100))
})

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
    class="chrome-scope relative flex min-h-8 shrink-0 flex-wrap items-center justify-between gap-x-4 gap-y-1 border-t border-line bg-sidebar/50 px-4 py-1 text-[11px] text-ink/55"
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
      <button
        type="button"
        class="flex items-center gap-1 rounded px-1.5 py-0.5 transition hover:bg-surface-muted"
        :title="
          sensitiveEnabled
            ? `敏感词检测：命中 ${formatCount(sensitiveCount ?? 0)} 处，点击管理词库`
            : '敏感词检测已关闭，点击管理词库'
        "
        aria-label="敏感词库"
        @click="emit('openSensitiveWords')"
      >
        敏感词
        <strong
          class="font-medium"
          :class="
            !sensitiveEnabled
              ? 'text-ink/35'
              : (sensitiveCount ?? 0) > 0
                ? 'text-danger'
                : 'text-ink/70'
          "
        >
          {{ sensitiveEnabled ? formatCount(sensitiveCount ?? 0) : '关' }}
        </strong>
        <span v-if="sensitiveEnabled">个</span>
      </button>

      <button
        v-if="dailyGoal && dailyGoal > 0"
        type="button"
        class="flex items-center gap-1.5 rounded px-1.5 py-0.5 transition hover:bg-surface-muted"
        data-daily-goal-trigger
        :title="`查看今日码字记录（每日计划 ${formatCount(dailyGoal)} 字）`"
        aria-label="查看今日码字记录"
        @click="emit('openDailyGoal')"
      >
        <span class="relative h-1 w-8 overflow-hidden rounded-full bg-line" aria-hidden="true">
          <span
            class="absolute inset-y-0 left-0 rounded-full bg-accent transition-[width] duration-500"
            :style="{ width: `${dailyGoalPercent}%` }"
          />
        </span>
        <span class="whitespace-nowrap">
          今日
          <strong class="font-medium text-ink/70">{{ formatCount(todayWords ?? 0) }}</strong>
          <span class="mx-0.5 text-ink/25">/</span>
          {{ formatCount(dailyGoal) }}
        </span>
      </button>

      <span v-if="showTime" class="hidden text-ink/40 sm:inline">{{ currentTime }}</span>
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
