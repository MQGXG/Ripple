<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { RouterLink } from 'vue-router'
import PageHeader from '@/components/ui/PageHeader.vue'
import { getReadingStats } from '@/features/stats/services/stats'
import {
  formatReadingDuration,
  formatStatsDate,
  formatStatsPercent,
  statsWeekdayLabel,
} from '@/features/stats/services/statsFormat'
import { toIpcError } from '@/services/ipc/invoke'
import type { ReadingStats } from '@/types/app'

const stats = ref<ReadingStats | null>(null)
const loading = ref(true)
const error = ref<string | null>(null)

const maxDailySeconds = computed(() => {
  const values = stats.value?.daily.map((item) => item.seconds) ?? []
  return Math.max(1, ...values)
})

const maxBookSeconds = computed(() => {
  const values = stats.value?.topBooks.map((item) => item.seconds) ?? []
  return Math.max(1, ...values)
})

const contentItems = computed(() => {
  const counts = stats.value?.counts
  return [
    { label: '书籍', value: counts?.books ?? 0 },
    { label: '开始阅读', value: counts?.booksStarted ?? 0 },
    { label: '已读完', value: counts?.booksFinished ?? 0 },
    { label: '摘录', value: counts?.excerpts ?? 0 },
    { label: '笔记', value: counts?.notes ?? 0 },
    { label: '标签', value: counts?.tags ?? 0 },
    { label: '高亮', value: counts?.highlights ?? 0 },
    { label: '书签', value: counts?.bookmarks ?? 0 },
  ]
})

function formatDuration(seconds: number): string {
  return formatReadingDuration(seconds)
}

function formatShortDate(date: string): string {
  return formatStatsDate(date)
}

function weekdayLabel(date: string): string {
  return statsWeekdayLabel(date)
}

function percentLabel(value: number): string {
  return formatStatsPercent(value)
}

async function load() {
  loading.value = true
  error.value = null

  try {
    stats.value = await getReadingStats()
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

onMounted(() => {
  void load()
})
</script>

<template>
  <section class="mx-auto max-w-5xl px-6 py-8">
    <PageHeader
      eyebrow="统计"
      title="阅读统计"
      description="记录阅读时长、连续天数与内容积累。数据只保存在本地资料库。"
    >
      <template #actions>
        <button
          type="button"
          class="rounded-md border border-line px-3 py-1.5 text-xs text-ink/60 transition hover:bg-surface-muted hover:text-ink"
          :disabled="loading"
          @click="load"
        >
          刷新
        </button>
      </template>
    </PageHeader>

    <p v-if="loading" class="py-16 text-center text-sm text-ink/40">正在汇总阅读数据…</p>
    <p v-else-if="error" class="py-16 text-center text-sm text-danger">{{ error }}</p>

    <div v-else-if="stats" class="space-y-6">
      <div class="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
        <article class="rounded-xl border border-line bg-surface/60 p-5">
          <p class="text-xs text-ink/45">累计阅读</p>
          <p class="mt-2 text-2xl font-semibold tabular-nums">{{ formatDuration(stats.totalSeconds) }}</p>
          <p class="mt-1 text-[11px] text-ink/35">近一年活跃 {{ stats.activeDays }} 天</p>
        </article>
        <article class="rounded-xl border border-line bg-surface/60 p-5">
          <p class="text-xs text-ink/45">今日阅读</p>
          <p class="mt-2 text-2xl font-semibold tabular-nums">{{ formatDuration(stats.todaySeconds) }}</p>
          <p class="mt-1 text-[11px] text-ink/35">按本地日期统计</p>
        </article>
        <article class="rounded-xl border border-line bg-surface/60 p-5">
          <p class="text-xs text-ink/45">近 7 天</p>
          <p class="mt-2 text-2xl font-semibold tabular-nums">{{ formatDuration(stats.weekSeconds) }}</p>
          <p class="mt-1 text-[11px] text-ink/35">含今日</p>
        </article>
        <article class="rounded-xl border border-line bg-surface/60 p-5">
          <p class="text-xs text-ink/45">连续阅读</p>
          <p class="mt-2 text-2xl font-semibold tabular-nums">{{ stats.streakDays }} 天</p>
          <p class="mt-1 text-[11px] text-ink/35">今天未读时从昨天起算</p>
        </article>
      </div>

      <section class="rounded-xl border border-line bg-surface/60 p-5">
        <div class="flex items-baseline justify-between gap-3">
          <h2 class="text-sm font-medium">近 7 天阅读时长</h2>
          <span class="text-[11px] text-ink/35">{{ formatDuration(stats.weekSeconds) }}</span>
        </div>
        <div class="mt-5 flex h-48 items-end gap-2 sm:gap-3">
          <div
            v-for="item in stats.daily"
            :key="item.date"
            class="flex h-full min-w-0 flex-1 flex-col items-center justify-end gap-2"
          >
            <span class="text-[10px] tabular-nums text-ink/40">
              {{ item.seconds > 0 ? formatDuration(item.seconds) : '' }}
            </span>
            <div
              class="w-full max-w-14 rounded-t bg-accent/70 transition-[height]"
              :style="{
                height: `${Math.max(item.seconds > 0 ? 6 : 2, (item.seconds / maxDailySeconds) * 128)}px`,
              }"
              :title="`${item.date} ${formatDuration(item.seconds)}`"
            ></div>
            <span class="text-[10px] text-ink/45">{{ formatShortDate(item.date) }}</span>
            <span class="text-[10px] text-ink/30">周{{ weekdayLabel(item.date) }}</span>
          </div>
        </div>
      </section>

      <div class="grid gap-6 lg:grid-cols-[1.1fr_0.9fr]">
        <section class="rounded-xl border border-line bg-surface/60 p-5">
          <h2 class="text-sm font-medium">内容积累</h2>
          <div class="mt-4 grid grid-cols-2 gap-3 sm:grid-cols-4">
            <div
              v-for="item in contentItems"
              :key="item.label"
              class="rounded-lg border border-line bg-canvas/50 px-3 py-3"
            >
              <p class="text-[11px] text-ink/40">{{ item.label }}</p>
              <p class="mt-1 text-xl font-semibold tabular-nums">{{ item.value }}</p>
            </div>
          </div>

          <h2 class="mt-6 text-sm font-medium">阅读时长排行</h2>
          <div v-if="stats.topBooks.length === 0" class="mt-3 text-xs text-ink/40">
            还没有阅读时长记录。
          </div>
          <ul v-else class="mt-3 space-y-2">
            <li v-for="book in stats.topBooks" :key="book.bookId" class="space-y-1">
              <div class="flex items-center justify-between gap-3 text-xs">
                <RouterLink
                  :to="{ name: 'reader', params: { id: book.bookId } }"
                  class="truncate text-ink/70 transition hover:text-accent"
                >
                  {{ book.title }}
                </RouterLink>
                <span class="shrink-0 tabular-nums text-ink/40">{{ formatDuration(book.seconds) }}</span>
              </div>
              <div class="h-1.5 overflow-hidden rounded-full bg-surface-muted">
                <div
                  class="h-full rounded-full bg-accent/70"
                  :style="{ width: `${(book.seconds / maxBookSeconds) * 100}%` }"
                ></div>
              </div>
            </li>
          </ul>
        </section>

        <section class="rounded-xl border border-line bg-surface/60 p-5">
          <h2 class="text-sm font-medium">最近阅读</h2>
          <div v-if="stats.recentBooks.length === 0" class="mt-3 text-xs text-ink/40">
            还没有阅读记录。
          </div>
          <ul v-else class="mt-3 space-y-2">
            <li
              v-for="book in stats.recentBooks"
              :key="book.bookId"
              class="rounded-lg border border-line bg-canvas/50 px-3 py-2.5"
            >
              <div class="flex items-center justify-between gap-3">
                <RouterLink
                  :to="{ name: 'reader', params: { id: book.bookId } }"
                  class="min-w-0 truncate text-sm text-ink/75 transition hover:text-accent"
                >
                  {{ book.title }}
                </RouterLink>
                <span class="shrink-0 text-[11px] tabular-nums text-ink/40">
                  {{ percentLabel(book.progressPercent) }}
                </span>
              </div>
              <p class="mt-1 text-[11px] text-ink/35">{{ book.lastReadAt.slice(0, 16).replace('T', ' ') }}</p>
            </li>
          </ul>
        </section>
      </div>

      <p class="text-[11px] leading-5 text-ink/35">
        阅读时长在阅读器中按可见窗口累计，每 2 分钟或离开阅读器时写入一次；隐藏窗口不计时。
      </p>
    </div>
  </section>
</template>
