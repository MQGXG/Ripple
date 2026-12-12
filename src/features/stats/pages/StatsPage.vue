<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue'
import { RouterLink } from 'vue-router'
import PageHeader from '@/components/ui/PageHeader.vue'
import WritingStatsPanel from '@/features/stats/components/WritingStatsPanel.vue'
import { getReadingStats, setReadingGoals, type ReadingGoalInput } from '@/features/stats/services/stats'
import {
  addDays,
  dateKey,
  formatNumber,
  formatReadingDuration,
  formatReadingSpeed,
  formatStatsPercent,
  parseDateKey,
  statsWeekdayLabel,
} from '@/features/stats/services/statsFormat'
import { toIpcError } from '@/services/ipc/invoke'
import type { ReadingStats } from '@/types/app'

type Period = 'week' | 'month' | 'year'
type StatsView = 'reading' | 'writing'

const stats = ref<ReadingStats | null>(null)
const loading = ref(true)
const error = ref<string | null>(null)
const view = ref<StatsView>('reading')
const writingPanel = ref<InstanceType<typeof WritingStatsPanel> | null>(null)
const period = ref<Period>('week')
const anchor = ref(dateKey(new Date()))
const calendarMonth = ref(dateKey(new Date()).slice(0, 7))

const dailyMap = computed(() => {
  const map = new Map<string, number>()

  for (const item of stats.value?.daily ?? []) {
    map.set(item.date, item.seconds)
  }

  return map
})

const goalDrafts = reactive({ day: '', week: '', month: '' })
const goalSaving = ref(false)
const goalError = ref<string | null>(null)

const goalItems = computed(() => {
  const values = stats.value
  const targets = new Map((values?.goals ?? []).map((goal) => [goal.period, goal.targetSeconds]))

  return [
    {
      key: 'day' as const,
      label: '每日目标',
      seconds: values?.todaySeconds ?? 0,
      target: targets.get('day') ?? 0,
    },
    {
      key: 'week' as const,
      label: '近 7 天目标',
      seconds: values?.weekSeconds ?? 0,
      target: targets.get('week') ?? 0,
    },
    {
      key: 'month' as const,
      label: '本月目标',
      seconds: values?.monthSeconds ?? 0,
      target: targets.get('month') ?? 0,
    },
  ]
})

const hourlyMax = computed(() =>
  Math.max(1, ...(stats.value?.hourly.map((item) => item.seconds) ?? [])),
)
const peakHour = computed(() => {
  const items = stats.value?.hourly ?? []
  let best = items[0]

  for (const item of items) {
    if (!best || item.seconds > best.seconds) best = item
  }

  return best && best.seconds > 0 ? best.hour : null
})

const minDate = computed(() => stats.value?.daily[0]?.date ?? dateKey(new Date()))
const maxDate = computed(() => {
  const daily = stats.value?.daily ?? []
  return daily[daily.length - 1]?.date ?? dateKey(new Date())
})

const periodTabs: Array<{ value: Period; label: string }> = [
  { value: 'week', label: '周' },
  { value: 'month', label: '月' },
  { value: 'year', label: '年' },
]

const viewTabs: Array<{ value: StatsView; label: string }> = [
  { value: 'reading', label: '阅读统计' },
  { value: 'writing', label: '码字统计' },
]

function startOfWeek(date: Date): Date {
  const next = new Date(date)
  const weekday = (next.getDay() + 6) % 7
  next.setDate(next.getDate() - weekday)
  return next
}

function periodRange(value: Period, anchorKey: string) {
  const date = parseDateKey(anchorKey)

  if (value === 'week') {
    const start = startOfWeek(date)
    return { start, end: addDays(start, 6) }
  }

  if (value === 'month') {
    return {
      start: new Date(date.getFullYear(), date.getMonth(), 1),
      end: new Date(date.getFullYear(), date.getMonth() + 1, 0),
    }
  }

  return {
    start: new Date(date.getFullYear(), 0, 1),
    end: new Date(date.getFullYear(), 11, 31),
  }
}

const range = computed(() => periodRange(period.value, anchor.value))

function daySeconds(key: string): number {
  return dailyMap.value.get(key) ?? 0
}

const periodDays = computed(() => {
  const days: Array<{ date: string; seconds: number }> = []
  let cursor = new Date(range.value.start)

  while (cursor <= range.value.end) {
    const key = dateKey(cursor)
    days.push({ date: key, seconds: daySeconds(key) })
    cursor = addDays(cursor, 1)
  }

  return days
})

const periodElapsedDays = computed(() => {
  const last = maxDate.value
  return periodDays.value.filter((day) => day.date <= last).length
})

const chartBuckets = computed(() => {
  if (period.value === 'year') {
    return Array.from({ length: 12 }, (_, index) => {
      const year = range.value.start.getFullYear()
      const prefix = `${year}-${String(index + 1).padStart(2, '0')}`
      const seconds = periodDays.value
        .filter((day) => day.date.startsWith(prefix))
        .reduce((sum, day) => sum + day.seconds, 0)
      return { key: prefix, label: `${index + 1}月`, sublabel: '', seconds, showLabel: true }
    })
  }

  return periodDays.value.map((day, index) => {
    const date = parseDateKey(day.date)
    const dense = period.value === 'month'
    return {
      key: day.date,
      label: dense ? String(date.getDate()) : `${date.getMonth() + 1}/${date.getDate()}`,
      sublabel: dense ? '' : `周${statsWeekdayLabel(day.date)}`,
      seconds: day.seconds,
      showLabel:
        !dense || index === 0 || index === periodDays.value.length - 1 || date.getDate() % 5 === 0,
    }
  })
})

const chartMax = computed(() => Math.max(1, ...chartBuckets.value.map((bucket) => bucket.seconds)))
const maxBookSeconds = computed(() =>
  Math.max(1, ...(stats.value?.bookStats.map((book) => book.seconds) ?? [])),
)
const periodTotal = computed(() =>
  periodDays.value.reduce((sum, day) => sum + day.seconds, 0),
)
const periodAverage = computed(() =>
  periodElapsedDays.value > 0 ? Math.round(periodTotal.value / periodElapsedDays.value) : 0,
)
const periodBest = computed(() => {
  let best: { date: string; seconds: number } | null = null

  for (const day of periodDays.value) {
    if (!best || day.seconds > best.seconds) best = day
  }

  return best
})

const rangeLabel = computed(() => {
  const start = range.value.start
  const end = range.value.end
  const startKey = dateKey(start)
  const endKey = dateKey(end)

  if (period.value === 'year') return `${start.getFullYear()} 年`
  if (period.value === 'month') return `${start.getFullYear()} 年 ${start.getMonth() + 1} 月`
  return `${startKey} – ${endKey}`
})

function canShift(direction: number): boolean {
  const nextAnchor = new Date(range.value.start)

  if (period.value === 'week') nextAnchor.setDate(nextAnchor.getDate() + direction * 7)
  else if (period.value === 'month') nextAnchor.setMonth(nextAnchor.getMonth() + direction)
  else nextAnchor.setFullYear(nextAnchor.getFullYear() + direction)

  const next = periodRange(period.value, dateKey(nextAnchor))

  if (direction > 0) return dateKey(next.start) <= maxDate.value
  return dateKey(next.end) >= minDate.value
}

function shiftPeriod(direction: number) {
  if (!canShift(direction)) return

  if (period.value === 'week') {
    anchor.value = dateKey(addDays(range.value.start, direction * 7))
  } else if (period.value === 'month') {
    const next = new Date(range.value.start)
    next.setMonth(next.getMonth() + direction)
    anchor.value = dateKey(next)
  } else {
    const next = new Date(range.value.start)
    next.setFullYear(next.getFullYear() + direction)
    anchor.value = dateKey(next)
  }
}

function heatLevel(seconds: number): number {
  if (seconds <= 0) return 0
  if (seconds < 10 * 60) return 1
  if (seconds < 30 * 60) return 2
  if (seconds < 60 * 60) return 3
  return 4
}

function heatClass(seconds: number): string {
  return ['bg-surface-muted', 'bg-accent/20', 'bg-accent/40', 'bg-accent/60', 'bg-accent/80'][
    heatLevel(seconds)
  ] ?? 'bg-surface-muted'
}

const heatmap = computed(() => {
  const end = addDays(startOfWeek(new Date()), 6)
  const start = addDays(end, -7 * 52 - 6)
  const weeks: Array<Array<{ date: string; seconds: number; level: number }>> = []
  let cursor = start

  while (cursor <= end) {
    const week: Array<{ date: string; seconds: number; level: number }> = []

    for (let index = 0; index < 7; index += 1) {
      const key = dateKey(cursor)
      const seconds = daySeconds(key)
      week.push({ date: key, seconds, level: heatLevel(seconds) })
      cursor = addDays(cursor, 1)
    }

    weeks.push(week)
  }

  return weeks
})

const heatmapTotal = computed(() =>
  heatmap.value.flat().reduce((sum, day) => sum + day.seconds, 0),
)

const heatmapMonths = computed(() => {
  const months: Array<{ label: string; start: number; span: number }> = []
  let current: { label: string; start: number; span: number } | null = null

  for (let index = 0; index < heatmap.value.length; index += 1) {
    const first = heatmap.value[index]?.[0]
    if (!first) continue
    const label = `${parseDateKey(first.date).getMonth() + 1} 月`

    if (!current || current.label !== label) {
      current = { label, start: index + 1, span: 1 }
      months.push(current)
    } else {
      current.span += 1
    }
  }

  return months.filter((month) => month.span > 0)
})

const calendarDays = computed(() => {
  const [year, month] = calendarMonth.value.split('-').map(Number)
  const first = new Date(year ?? 1970, (month ?? 1) - 1, 1)
  const daysInMonth = new Date(first.getFullYear(), first.getMonth() + 1, 0).getDate()
  const leading = (first.getDay() + 6) % 7
  const cells: Array<{ date: string; seconds: number; day: number } | null> = []

  for (let index = 0; index < leading; index += 1) cells.push(null)

  for (let day = 1; day <= daysInMonth; day += 1) {
    const key = dateKey(new Date(first.getFullYear(), first.getMonth(), day))
    cells.push({ date: key, seconds: daySeconds(key), day })
  }

  while (cells.length % 7 !== 0) cells.push(null)

  return cells
})

const calendarTotal = computed(() =>
  calendarDays.value.reduce((sum, cell) => sum + (cell?.seconds ?? 0), 0),
)

const calendarLabel = computed(() => {
  const [year, month] = calendarMonth.value.split('-').map(Number)
  return `${year} 年 ${month} 月`
})

function canShiftCalendar(direction: number): boolean {
  const [year, month] = calendarMonth.value.split('-').map(Number)
  return direction > 0
    ? dateKey(new Date(year ?? 1970, month ?? 1, 1)) <= maxDate.value
    : dateKey(new Date(year ?? 1970, (month ?? 1) - 2, 0)) >= minDate.value
}

function shiftCalendar(direction: number) {
  if (!canShiftCalendar(direction)) return
  const [year, month] = calendarMonth.value.split('-').map(Number)
  const next = new Date(year ?? 1970, (month ?? 1) - 1 + direction, 1)
  calendarMonth.value = dateKey(next).slice(0, 7)
}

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

function formatShortDate(key: string): string {
  const date = parseDateKey(key)
  return `${date.getMonth() + 1}/${date.getDate()}`
}

function formatDateTime(value: string): string {
  return value.slice(0, 16).replace('T', ' ')
}

function goalPercent(seconds: number, target: number): number {
  if (target <= 0) return 0
  return Math.min(1, seconds / target)
}

function syncGoalDrafts() {
  for (const item of goalItems.value) {
    goalDrafts[item.key] = item.target > 0 ? String(Math.round(item.target / 60)) : ''
  }
}

function formatLabel(format: string): string {
  return format.toUpperCase()
}

async function saveGoals() {
  if (goalSaving.value) return

  const parse = (value: string): number => {
    const minutes = Number.parseInt(value, 10)
    return Number.isFinite(minutes) && minutes > 0 ? minutes * 60 : 0
  }
  const goals: ReadingGoalInput[] = [
    { period: 'day', targetSeconds: parse(goalDrafts.day) },
    { period: 'week', targetSeconds: parse(goalDrafts.week) },
    { period: 'month', targetSeconds: parse(goalDrafts.month) },
  ]

  goalSaving.value = true
  goalError.value = null

  try {
    await setReadingGoals(goals)
    await load()
  } catch (cause) {
    goalError.value = toIpcError(cause).message
  } finally {
    goalSaving.value = false
  }
}

async function load() {
  loading.value = true
  error.value = null

  try {
    stats.value = await getReadingStats()
    syncGoalDrafts()
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

async function refreshActive() {
  if (view.value === 'reading') {
    await load()
    return
  }

  await writingPanel.value?.reload()
}

onMounted(() => {
  void load()
})
</script>

<template>
  <section class="px-6 py-6 lg:px-10 lg:py-8">
    <PageHeader
      title="数据统计"
      description="记录阅读与写作数据：时长、字数、速度、连续天数与内容积累。数据只保存在本地资料库。"
    >
      <template #actions>
        <button
          type="button"
          class="rounded-md border border-line px-3 py-1.5 text-xs text-ink/60 transition hover:bg-surface-muted hover:text-ink"
          :disabled="view === 'reading' && loading"
          @click="refreshActive"
        >
          刷新
        </button>
      </template>
    </PageHeader>

    <div class="mb-6 flex items-center gap-1 rounded-lg border border-line bg-canvas/60 p-1" role="tablist" aria-label="统计类型">
      <button
        v-for="tab in viewTabs"
        :key="tab.value"
        type="button"
        role="tab"
        :aria-selected="view === tab.value"
        class="rounded-md px-4 py-1.5 text-xs transition"
        :class="view === tab.value ? 'bg-surface-muted text-ink' : 'text-ink/45 hover:text-ink'"
        @click="view = tab.value"
      >
        {{ tab.label }}
      </button>
    </div>

    <template v-if="view === 'reading'">
    <p v-if="loading" class="py-16 text-center text-sm text-ink/40">正在汇总阅读数据…</p>
    <p v-else-if="error" class="py-16 text-center text-sm text-danger">{{ error }}</p>

    <div v-else-if="stats" class="space-y-6">
      <section class="rounded-xl border border-line bg-surface/60 p-5">
        <div class="flex flex-wrap items-center justify-between gap-3">
          <div class="flex items-center gap-1 rounded-lg border border-line bg-canvas/60 p-1" role="tablist" aria-label="阅读统计时间范围">
            <button
              v-for="tab in periodTabs"
              :key="tab.value"
              type="button"
              role="tab"
              :aria-selected="period === tab.value"
              class="rounded-md px-4 py-1.5 text-xs transition"
              :class="period === tab.value ? 'bg-surface-muted text-ink' : 'text-ink/45 hover:text-ink'"
              @click="period = tab.value"
            >
              {{ tab.label }}
            </button>
          </div>
          <div class="flex items-center gap-2 text-xs">
            <button
              type="button"
              class="rounded px-2 py-1 text-ink/45 transition hover:bg-surface-muted hover:text-ink disabled:opacity-30"
              :disabled="!canShift(-1)"
              aria-label="上一时间段"
              @click="shiftPeriod(-1)"
            >
              ‹
            </button>
            <span class="min-w-32 text-center text-ink/60">{{ rangeLabel }}</span>
            <button
              type="button"
              class="rounded px-2 py-1 text-ink/45 transition hover:bg-surface-muted hover:text-ink disabled:opacity-30"
              :disabled="!canShift(1)"
              aria-label="下一时间段"
              @click="shiftPeriod(1)"
            >
              ›
            </button>
          </div>
        </div>

        <div class="mt-5 grid gap-5 xl:grid-cols-[minmax(0,1fr)_minmax(260px,320px)] xl:items-end">
          <div class="grid gap-3 sm:grid-cols-3 xl:order-2 xl:grid-cols-1">
            <div class="rounded-lg border border-line bg-canvas/40 px-3 py-2.5">
              <p class="text-[11px] text-ink/40">本期阅读</p>
              <p class="mt-1 text-xl font-semibold tabular-nums">{{ formatReadingDuration(periodTotal) }}</p>
            </div>
            <div class="rounded-lg border border-line bg-canvas/40 px-3 py-2.5">
              <p class="text-[11px] text-ink/40">日均</p>
              <p class="mt-1 text-xl font-semibold tabular-nums">{{ formatReadingDuration(periodAverage) }}</p>
            </div>
            <div class="rounded-lg border border-line bg-canvas/40 px-3 py-2.5">
              <p class="text-[11px] text-ink/40">单日最多</p>
              <p class="mt-1 text-xl font-semibold tabular-nums">
                {{ formatReadingDuration(periodBest?.seconds ?? 0) }}
              </p>
              <p class="mt-0.5 text-[11px] text-ink/30">
                {{ periodBest && periodBest.seconds > 0 ? formatShortDate(periodBest.date) : '暂无记录' }}
              </p>
            </div>
          </div>

          <div class="min-w-0 xl:order-1">
            <div class="flex h-48 items-end gap-1.5">
              <div
                v-for="bucket in chartBuckets"
                :key="bucket.key"
                class="flex h-full min-w-0 flex-1 flex-col items-center justify-end gap-1"
              >
                <span v-if="bucket.seconds > 0" class="text-[9px] tabular-nums text-ink/40">
                  {{ period === 'year' ? formatReadingDuration(bucket.seconds) : '' }}
                </span>
                <div
                  class="w-full rounded-t bg-accent/70 transition-[height]"
                  :class="period === 'year' ? 'max-w-24' : ''"
                  :style="{
                    height: `${Math.max(bucket.seconds > 0 ? 6 : 2, (bucket.seconds / chartMax) * 128)}px`,
                  }"
                  :title="`${bucket.key} ${formatReadingDuration(bucket.seconds)}`"
                ></div>
                <span
                  v-if="bucket.showLabel !== false"
                  class="max-w-full truncate text-[9px] text-ink/45"
                >
                  {{ bucket.label }}
                </span>
                <span v-if="bucket.sublabel" class="text-[9px] text-ink/30">{{ bucket.sublabel }}</span>
              </div>
            </div>
          </div>
        </div>
      </section>

      <div class="grid gap-6 lg:grid-cols-2">
        <section class="rounded-xl border border-line bg-surface/60 p-5">
          <div class="flex items-center justify-between gap-3">
            <h2 class="text-sm font-medium">阅读目标</h2>
            <span class="text-[11px] text-ink/35">0 或留空表示不设置</span>
          </div>

          <div class="mt-4 space-y-3">
            <div v-for="item in goalItems" :key="item.key">
              <div class="flex items-center justify-between gap-3 text-xs">
                <span class="text-ink/55">{{ item.label }}</span>
                <span class="tabular-nums text-ink/45">
                  {{ formatReadingDuration(item.seconds) }}
                  <span v-if="item.target > 0"> / {{ formatReadingDuration(item.target) }}</span>
                </span>
              </div>
              <div class="mt-1.5 h-2 overflow-hidden rounded-full bg-surface-muted">
                <div
                  class="h-full rounded-full bg-accent/70"
                  :style="{ width: `${goalPercent(item.seconds, item.target) * 100}%` }"
                ></div>
              </div>
            </div>
          </div>

          <div class="mt-4 grid grid-cols-3 gap-2">
            <label class="text-[11px] text-ink/45">
              日（分钟）
              <input
                v-model="goalDrafts.day"
                type="number"
                min="0"
                step="5"
                class="mt-1 w-full rounded-md border border-line bg-surface px-2 py-1 text-xs tabular-nums outline-none focus:border-accent"
              />
            </label>
            <label class="text-[11px] text-ink/45">
              周（分钟）
              <input
                v-model="goalDrafts.week"
                type="number"
                min="0"
                step="10"
                class="mt-1 w-full rounded-md border border-line bg-surface px-2 py-1 text-xs tabular-nums outline-none focus:border-accent"
              />
            </label>
            <label class="text-[11px] text-ink/45">
              月（分钟）
              <input
                v-model="goalDrafts.month"
                type="number"
                min="0"
                step="30"
                class="mt-1 w-full rounded-md border border-line bg-surface px-2 py-1 text-xs tabular-nums outline-none focus:border-accent"
              />
            </label>
          </div>
          <div class="mt-2 flex items-center justify-between gap-3">
            <span v-if="goalError" class="text-[11px] text-danger">{{ goalError }}</span>
            <span v-else class="text-[11px] text-ink/30">按本地日期统计</span>
            <button
              type="button"
              class="rounded-md bg-accent px-3 py-1 text-xs font-medium text-on-accent transition hover:opacity-90 disabled:opacity-50"
              :disabled="goalSaving"
              @click="saveGoals"
            >
              {{ goalSaving ? '保存中…' : '保存目标' }}
            </button>
          </div>
        </section>

        <section class="rounded-xl border border-line bg-surface/60 p-5">
          <div class="flex items-baseline justify-between gap-3">
            <h2 class="text-sm font-medium">阅读时段</h2>
            <span class="text-[11px] text-ink/35">
              {{ peakHour !== null ? `最常在 ${peakHour}:00 阅读` : '近 30 天暂无记录' }}
            </span>
          </div>
          <div class="mt-5 flex h-36 items-end gap-1">
            <div
              v-for="item in stats.hourly"
              :key="item.hour"
              class="flex h-full min-w-0 flex-1 flex-col items-center justify-end gap-1"
            >
              <div
                class="w-full rounded-t bg-accent/60"
                :style="{
                  height: `${Math.max(item.seconds > 0 ? 4 : 1, (item.seconds / hourlyMax) * 112)}px`,
                }"
                :title="`${item.hour}:00 ${formatReadingDuration(item.seconds)}`"
              ></div>
              <span class="text-[9px] tabular-nums text-ink/30">
                {{ item.hour % 3 === 0 ? item.hour : '' }}
              </span>
            </div>
          </div>
          <p class="mt-2 text-[11px] text-ink/35">按会话开始时间归入小时，近 30 天数据。</p>
        </section>
      </div>

      <section class="rounded-xl border border-line bg-surface/60 p-5">
        <div class="flex items-baseline justify-between gap-3">
          <h2 class="text-sm font-medium">阅读活动</h2>
          <span class="text-[11px] text-ink/35">近一年共 {{ formatReadingDuration(heatmapTotal) }}</span>
        </div>

        <div class="mt-4 pb-1">
          <div class="mx-auto w-full max-w-4xl">
            <div
              class="mb-1 ml-[18px] grid gap-[2px] text-[9px] text-ink/35"
              :style="{ gridTemplateColumns: `repeat(${heatmap.length}, minmax(0, 1fr))` }"
            >
              <span
                v-for="month in heatmapMonths"
                :key="`${month.label}-${month.start}`"
                :style="{ gridColumn: `${month.start} / span ${month.span}` }"
              >
                {{ month.label }}
              </span>
            </div>
            <div class="flex gap-[2px]">
              <div class="mr-1 flex w-4 shrink-0 flex-col justify-between text-[9px] text-ink/30">
                <span v-for="day in ['一', '二', '三', '四', '五', '六', '日']" :key="day">{{ day }}</span>
              </div>
              <div
                class="grid min-w-0 flex-1 gap-[2px]"
                :style="{ gridTemplateColumns: `repeat(${heatmap.length}, minmax(0, 1fr))` }"
              >
                <div v-for="(week, index) in heatmap" :key="index" class="flex flex-col gap-[2px]">
                  <span
                    v-for="day in week"
                    :key="day.date"
                    class="aspect-square w-full rounded-[2px]"
                    :class="heatClass(day.seconds)"
                    :title="`${day.date} ${formatReadingDuration(day.seconds)}`"
                  ></span>
                </div>
              </div>
            </div>
            <div class="mt-2 flex items-center justify-end gap-1.5 text-[9px] text-ink/35">
              <span>少</span>
              <span class="h-[10px] w-[10px] rounded-[2px] bg-surface-muted"></span>
              <span class="h-[10px] w-[10px] rounded-[2px] bg-accent/20"></span>
              <span class="h-[10px] w-[10px] rounded-[2px] bg-accent/40"></span>
              <span class="h-[10px] w-[10px] rounded-[2px] bg-accent/60"></span>
              <span class="h-[10px] w-[10px] rounded-[2px] bg-accent/80"></span>
              <span>多</span>
            </div>
          </div>
        </div>
      </section>

      <div class="grid gap-6 lg:grid-cols-[1.15fr_0.85fr]">
        <section class="rounded-xl border border-line bg-surface/60 p-5">
          <div class="flex flex-wrap items-center justify-between gap-3">
            <h2 class="text-sm font-medium">读书日历</h2>
            <div class="flex items-center gap-2 text-xs">
              <button
                type="button"
                class="rounded px-2 py-1 text-ink/45 transition hover:bg-surface-muted hover:text-ink disabled:opacity-30"
                :disabled="!canShiftCalendar(-1)"
                aria-label="上个月"
                @click="shiftCalendar(-1)"
              >
                ‹
              </button>
              <span class="min-w-24 text-center text-ink/60">{{ calendarLabel }}</span>
              <button
                type="button"
                class="rounded px-2 py-1 text-ink/45 transition hover:bg-surface-muted hover:text-ink disabled:opacity-30"
                :disabled="!canShiftCalendar(1)"
                aria-label="下个月"
                @click="shiftCalendar(1)"
              >
                ›
              </button>
            </div>
          </div>

          <div class="mx-auto mt-3 grid w-full max-w-2xl grid-cols-7 gap-1 text-center text-[10px] text-ink/35">
            <span v-for="day in ['一', '二', '三', '四', '五', '六', '日']" :key="day">{{ day }}</span>
          </div>
          <div class="mx-auto mt-1 grid w-full max-w-2xl grid-cols-7 gap-1">
            <div
              v-for="(cell, index) in calendarDays"
              :key="cell?.date ?? `blank-${index}`"
              class="flex min-h-12 flex-col rounded border px-1 py-1"
              :class="cell ? 'border-line bg-canvas/40' : 'border-transparent'"
              :title="cell ? `${cell.date} ${formatReadingDuration(cell.seconds)}` : ''"
            >
              <template v-if="cell">
                <span class="text-[10px] tabular-nums text-ink/60">{{ cell.day }}</span>
                <span
                  v-if="cell.seconds > 0"
                  class="mt-auto rounded px-1 text-[9px] tabular-nums text-ink/55"
                  :class="heatClass(cell.seconds)"
                >
                  {{ Math.max(1, Math.round(cell.seconds / 60)) }} 分
                </span>
              </template>
            </div>
          </div>
          <p class="mt-2 text-[11px] text-ink/35">本月共 {{ formatReadingDuration(calendarTotal) }}</p>
        </section>

        <section class="space-y-3">
          <div class="grid gap-3 sm:grid-cols-2">
            <article class="rounded-xl border border-line bg-surface/60 p-4">
              <p class="text-[11px] text-ink/40">今天</p>
              <p class="mt-1 text-xl font-semibold tabular-nums">{{ formatReadingDuration(stats.todaySeconds) }}</p>
              <p class="mt-1 text-[11px] text-ink/35">{{ formatNumber(stats.todayCharacters) }} 字</p>
            </article>
            <article class="rounded-xl border border-line bg-surface/60 p-4">
              <p class="text-[11px] text-ink/40">今日阅读速度</p>
              <p class="mt-1 text-xl font-semibold tabular-nums">
                {{ formatReadingSpeed(stats.todayReadingSpeed) }}
              </p>
              <p class="mt-1 text-[11px] text-ink/35">按 TXT / PDF 估算</p>
            </article>
            <article class="rounded-xl border border-line bg-surface/60 p-4">
              <p class="text-[11px] text-ink/40">当前连续</p>
              <p class="mt-1 text-xl font-semibold tabular-nums">{{ stats.streakDays }} 天</p>
              <p class="mt-1 text-[11px] text-ink/35">今天未读时从昨天起算</p>
            </article>
            <article class="rounded-xl border border-line bg-surface/60 p-4">
              <p class="text-[11px] text-ink/40">最长连续</p>
              <p class="mt-1 text-xl font-semibold tabular-nums">{{ stats.longestStreakDays }} 天</p>
              <p class="mt-1 text-[11px] text-ink/35">近一年记录</p>
            </article>
          </div>

          <div class="rounded-xl border border-line bg-surface/60 p-4">
            <h2 class="text-sm font-medium">全部时间</h2>
            <div class="mt-3 grid grid-cols-2 gap-3">
              <div>
                <p class="text-[11px] text-ink/40">阅读时长</p>
                <p class="mt-0.5 text-lg font-semibold tabular-nums">{{ formatReadingDuration(stats.totalSeconds) }}</p>
              </div>
              <div>
                <p class="text-[11px] text-ink/40">阅读速度</p>
                <p class="mt-0.5 text-lg font-semibold tabular-nums">{{ formatReadingSpeed(stats.readingSpeed) }}</p>
              </div>
              <div>
                <p class="text-[11px] text-ink/40">总字数</p>
                <p class="mt-0.5 text-lg font-semibold tabular-nums">{{ formatNumber(stats.totalCharacters) }}</p>
              </div>
              <div>
                <p class="text-[11px] text-ink/40">总页数</p>
                <p class="mt-0.5 text-lg font-semibold tabular-nums">{{ formatNumber(stats.totalPages) }}</p>
              </div>
              <div>
                <p class="text-[11px] text-ink/40">阅读会话</p>
                <p class="mt-0.5 text-lg font-semibold tabular-nums">{{ formatNumber(stats.totalSessions) }}</p>
              </div>
              <div>
                <p class="text-[11px] text-ink/40">活跃天数</p>
                <p class="mt-0.5 text-lg font-semibold tabular-nums">{{ stats.activeDays }}</p>
              </div>
            </div>
          </div>
        </section>
      </div>

      <section class="rounded-xl border border-line bg-surface/60 p-5">
        <h2 class="text-sm font-medium">分格式统计</h2>
        <div v-if="stats.formatStats.length === 0" class="mt-3 text-xs text-ink/40">
          还没有阅读时长记录。
        </div>
        <div v-else class="mt-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
          <div
            v-for="item in stats.formatStats"
            :key="item.format"
            class="rounded-lg border border-line bg-canvas/50 px-3 py-3"
          >
            <div class="flex items-center justify-between gap-2">
              <span class="text-sm font-medium">{{ formatLabel(item.format) }}</span>
              <span class="text-[11px] tabular-nums text-ink/40">{{ item.sessions }} 次</span>
            </div>
            <p class="mt-2 text-lg font-semibold tabular-nums">{{ formatReadingDuration(item.seconds) }}</p>
            <p class="mt-1 text-[11px] text-ink/35">
              {{ formatReadingSpeed(item.readingSpeed) }}
              <span v-if="item.pages > 0"> · {{ item.pages }} 页</span>
            </p>
          </div>
        </div>
      </section>

      <section class="rounded-xl border border-line bg-surface/60 p-5">
        <h2 class="text-sm font-medium">内容积累</h2>
        <div class="mt-4 grid grid-cols-2 gap-3 sm:grid-cols-4 xl:grid-cols-8">
          <div
            v-for="item in contentItems"
            :key="item.label"
            class="rounded-lg border border-line bg-canvas/50 px-3 py-3"
          >
            <p class="text-[11px] text-ink/40">{{ item.label }}</p>
            <p class="mt-1 text-xl font-semibold tabular-nums">{{ item.value }}</p>
          </div>
        </div>
      </section>

      <div class="grid gap-6 lg:grid-cols-[1.15fr_0.85fr]">
        <section class="rounded-xl border border-line bg-surface/60 p-5">
          <h2 class="text-sm font-medium">按书籍统计</h2>
          <div v-if="stats.bookStats.length === 0" class="mt-3 text-xs text-ink/40">
            还没有阅读时长记录。
          </div>
          <ul v-else class="mt-3 space-y-3">
            <li v-for="book in stats.bookStats" :key="book.bookId" class="space-y-1.5">
              <div class="flex items-center justify-between gap-3">
                <RouterLink
                  :to="{ name: 'reader', params: { id: book.bookId } }"
                  class="min-w-0 truncate text-sm text-ink/75 transition hover:text-accent"
                >
                  {{ book.title }}
                </RouterLink>
                <span class="shrink-0 text-xs tabular-nums text-ink/45">
                  {{ formatReadingDuration(book.seconds) }}
                </span>
              </div>
              <div class="h-1.5 overflow-hidden rounded-full bg-surface-muted">
                <div
                  class="h-full rounded-full bg-accent/70"
                  :style="{ width: `${(book.seconds / maxBookSeconds) * 100}%` }"
                ></div>
              </div>
              <p class="text-[10px] text-ink/35">
                {{ book.sessions }} 次 · {{ formatStatsPercent(book.progressPercent) }}
                <span v-if="book.characters > 0"> · {{ formatNumber(book.characters) }} 字</span>
                <span v-if="book.pages > 0"> · {{ book.pages }} 页</span>
              </p>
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
                  {{ formatStatsPercent(book.progressPercent) }}
                </span>
              </div>
              <p class="mt-1 text-[11px] text-ink/35">{{ formatDateTime(book.lastReadAt) }}</p>
            </li>
          </ul>
        </section>
      </div>

      <p class="text-[11px] leading-5 text-ink/35">
        阅读时长按可见窗口累计，每 2 分钟或离开阅读器时写入；隐藏窗口不计时。阅读速度仅统计能估算字数或页数的格式，
        年鉴与日历按本地日期聚合，保留最近一年每日数据。
      </p>
    </div>
    </template>

    <WritingStatsPanel v-else ref="writingPanel" />
  </section>
</template>
