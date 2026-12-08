<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { RouterLink } from 'vue-router'
import { getWritingStats } from '@/features/stats/services/stats'
import {
  addDays,
  dateKey,
  formatNumber,
  formatReadingDuration,
  parseDateKey,
  statsWeekdayLabel,
} from '@/features/stats/services/statsFormat'
import { toIpcError } from '@/services/ipc/invoke'
import type { WritingStats } from '@/types/app'

type Period = 'week' | 'month' | 'year'

const stats = ref<WritingStats | null>(null)
const loading = ref(true)
const error = ref<string | null>(null)
const period = ref<Period>('week')
const anchor = ref(dateKey(new Date()))
const calendarMonth = ref(dateKey(new Date()).slice(0, 7))

const dayMap = computed(() => {
  const map = new Map<string, { characters: number; seconds: number }>()

  for (const item of stats.value?.daily ?? []) {
    map.set(item.date, { characters: item.characters, seconds: item.seconds })
  }

  return map
})

function dayCharacters(key: string): number {
  return dayMap.value.get(key)?.characters ?? 0
}

function daySeconds(key: string): number {
  return dayMap.value.get(key)?.seconds ?? 0
}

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

const periodDays = computed(() => {
  const days: Array<{ date: string; characters: number; seconds: number }> = []
  let cursor = new Date(range.value.start)

  while (cursor <= range.value.end) {
    const key = dateKey(cursor)
    days.push({ date: key, characters: dayCharacters(key), seconds: daySeconds(key) })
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
      const days = periodDays.value.filter((day) => day.date.startsWith(prefix))
      const characters = days.reduce((sum, day) => sum + day.characters, 0)
      const seconds = days.reduce((sum, day) => sum + day.seconds, 0)
      return {
        key: prefix,
        label: `${index + 1}月`,
        sublabel: '',
        characters,
        seconds,
        showLabel: true,
      }
    })
  }

  return periodDays.value.map((day, index) => {
    const date = parseDateKey(day.date)
    const dense = period.value === 'month'
    return {
      key: day.date,
      label: dense ? String(date.getDate()) : `${date.getMonth() + 1}/${date.getDate()}`,
      sublabel: dense ? '' : `周${statsWeekdayLabel(day.date)}`,
      characters: day.characters,
      seconds: day.seconds,
      showLabel:
        !dense || index === 0 || index === periodDays.value.length - 1 || date.getDate() % 5 === 0,
    }
  })
})

const chartMax = computed(() => Math.max(1, ...chartBuckets.value.map((bucket) => bucket.characters)))
const periodTotal = computed(() =>
  periodDays.value.reduce((sum, day) => sum + day.characters, 0),
)
const periodSeconds = computed(() =>
  periodDays.value.reduce((sum, day) => sum + day.seconds, 0),
)
const periodAverage = computed(() =>
  periodElapsedDays.value > 0 ? Math.round(periodTotal.value / periodElapsedDays.value) : 0,
)
const periodBest = computed(() => {
  let best: { date: string; characters: number; seconds: number } | null = null

  for (const day of periodDays.value) {
    if (!best || day.characters > best.characters) best = day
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

function heatLevel(characters: number): number {
  if (characters <= 0) return 0
  if (characters < 500) return 1
  if (characters < 1_500) return 2
  if (characters < 3_000) return 3
  return 4
}

function heatClass(characters: number): string {
  return ['bg-surface-muted', 'bg-accent/20', 'bg-accent/40', 'bg-accent/60', 'bg-accent/80'][
    heatLevel(characters)
  ] ?? 'bg-surface-muted'
}

const heatmap = computed(() => {
  const end = addDays(startOfWeek(new Date()), 6)
  const start = addDays(end, -7 * 52 - 6)
  const weeks: Array<Array<{ date: string; characters: number; seconds: number; level: number }>> = []
  let cursor = start

  while (cursor <= end) {
    const week: Array<{ date: string; characters: number; seconds: number; level: number }> = []

    for (let index = 0; index < 7; index += 1) {
      const key = dateKey(cursor)
      const characters = dayCharacters(key)
      week.push({ date: key, characters, seconds: daySeconds(key), level: heatLevel(characters) })
      cursor = addDays(cursor, 1)
    }

    weeks.push(week)
  }

  return weeks
})

const heatmapTotal = computed(() =>
  heatmap.value.flat().reduce((sum, day) => sum + day.characters, 0),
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
  const cells: Array<{ date: string; characters: number; seconds: number; day: number } | null> = []

  for (let index = 0; index < leading; index += 1) cells.push(null)

  for (let day = 1; day <= daysInMonth; day += 1) {
    const key = dateKey(new Date(first.getFullYear(), first.getMonth(), day))
    cells.push({ date: key, characters: dayCharacters(key), seconds: daySeconds(key), day })
  }

  while (cells.length % 7 !== 0) cells.push(null)

  return cells
})

const calendarTotal = computed(() =>
  calendarDays.value.reduce((sum, cell) => sum + (cell?.characters ?? 0), 0),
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

const hourlyMax = computed(() =>
  Math.max(1, ...(stats.value?.hourly.map((item) => item.characters) ?? [])),
)
const peakHour = computed(() => {
  const items = stats.value?.hourly ?? []
  let best = items[0]

  for (const item of items) {
    if (!best || item.characters > best.characters) best = item
  }

  return best && best.characters > 0 ? best.hour : null
})

const maxWorkWords = computed(() =>
  Math.max(1, ...(stats.value?.workStats.map((work) => work.wordCount) ?? [])),
)

function formatShortDate(key: string): string {
  const date = parseDateKey(key)
  return `${date.getMonth() + 1}/${date.getDate()}`
}

function formatDateTime(value: string): string {
  return value.slice(0, 16).replace('T', ' ')
}

function formatWritingSpeed(charactersPerHour: number): string {
  if (!Number.isFinite(charactersPerHour) || charactersPerHour <= 0) return '—'
  return `${formatNumber(charactersPerHour)} 字/小时`
}

function formatCompactNumber(value: number): string {
  if (!Number.isFinite(value) || value <= 0) return '0'
  if (value >= 100_000) return `${Math.round(value / 10_000)} 万`
  if (value >= 10_000) return `${(value / 10_000).toFixed(1)} 万`
  return formatNumber(value)
}

async function reload() {
  loading.value = true
  error.value = null

  try {
    stats.value = await getWritingStats()
  } catch (cause) {
    error.value = toIpcError(cause).message
  } finally {
    loading.value = false
  }
}

onMounted(() => {
  void reload()
})

defineExpose({ reload })
</script>

<template>
  <p v-if="loading" class="py-16 text-center text-sm text-ink/40">正在汇总码字数据…</p>
  <p v-else-if="error" class="py-16 text-center text-sm text-danger">{{ error }}</p>

  <div v-else-if="stats" class="space-y-6">
    <section class="rounded-xl border border-line bg-surface/60 p-5">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div class="flex items-center gap-1 rounded-lg border border-line bg-canvas/60 p-1" role="tablist" aria-label="码字统计时间范围">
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
            <p class="text-[11px] text-ink/40">本期码字</p>
            <p class="mt-1 text-xl font-semibold tabular-nums">{{ formatNumber(periodTotal) }}</p>
          </div>
          <div class="rounded-lg border border-line bg-canvas/40 px-3 py-2.5">
            <p class="text-[11px] text-ink/40">日均</p>
            <p class="mt-1 text-xl font-semibold tabular-nums">{{ formatNumber(periodAverage) }}</p>
          </div>
          <div class="rounded-lg border border-line bg-canvas/40 px-3 py-2.5">
            <p class="text-[11px] text-ink/40">单日最多</p>
            <p class="mt-1 text-xl font-semibold tabular-nums">
              {{ formatNumber(periodBest?.characters ?? 0) }}
            </p>
            <p class="mt-0.5 text-[11px] text-ink/30">
              {{ periodBest && periodBest.characters > 0 ? formatShortDate(periodBest.date) : '暂无记录' }}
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
              <span v-if="bucket.characters > 0" class="text-[9px] tabular-nums text-ink/40">
                {{ period === 'year' ? formatCompactNumber(bucket.characters) : '' }}
              </span>
              <div
                class="w-full rounded-t bg-accent/70 transition-[height]"
                :class="period === 'year' ? 'max-w-24' : ''"
                :style="{
                  height: `${Math.max(bucket.characters > 0 ? 6 : 2, (bucket.characters / chartMax) * 128)}px`,
                }"
                :title="`${bucket.key} ${formatNumber(bucket.characters)} 字 · ${formatReadingDuration(bucket.seconds)}`"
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
      <p class="mt-2 text-[11px] text-ink/35">
        本期写作 {{ formatReadingDuration(periodSeconds) }}，按本地日期聚合。
      </p>
    </section>

    <div class="grid gap-6 lg:grid-cols-2">
      <section class="rounded-xl border border-line bg-surface/60 p-5">
        <h2 class="text-sm font-medium">写作概览</h2>
        <div class="mt-4 grid gap-3 sm:grid-cols-2">
          <article class="rounded-lg border border-line bg-canvas/40 px-3 py-3">
            <p class="text-[11px] text-ink/40">今天</p>
            <p class="mt-1 text-xl font-semibold tabular-nums">{{ formatNumber(stats.todayCharacters) }}</p>
            <p class="mt-1 text-[11px] text-ink/35">{{ formatReadingDuration(stats.todaySeconds) }}</p>
          </article>
          <article class="rounded-lg border border-line bg-canvas/40 px-3 py-3">
            <p class="text-[11px] text-ink/40">近 7 天</p>
            <p class="mt-1 text-xl font-semibold tabular-nums">{{ formatNumber(stats.weekCharacters) }}</p>
            <p class="mt-1 text-[11px] text-ink/35">{{ formatReadingDuration(stats.weekSeconds) }}</p>
          </article>
          <article class="rounded-lg border border-line bg-canvas/40 px-3 py-3">
            <p class="text-[11px] text-ink/40">本月</p>
            <p class="mt-1 text-xl font-semibold tabular-nums">{{ formatNumber(stats.monthCharacters) }}</p>
            <p class="mt-1 text-[11px] text-ink/35">{{ formatReadingDuration(stats.monthSeconds) }}</p>
          </article>
          <article class="rounded-lg border border-line bg-canvas/40 px-3 py-3">
            <p class="text-[11px] text-ink/40">今日速度</p>
            <p class="mt-1 text-xl font-semibold tabular-nums">{{ formatWritingSpeed(stats.todayWritingSpeed) }}</p>
            <p class="mt-1 text-[11px] text-ink/35">按实际输入时间估算</p>
          </article>
        </div>
      </section>

      <section class="rounded-xl border border-line bg-surface/60 p-5">
        <div class="flex items-baseline justify-between gap-3">
          <h2 class="text-sm font-medium">码字时段</h2>
          <span class="text-[11px] text-ink/35">
            {{ peakHour !== null ? `最常在 ${peakHour}:00 写作` : '近 30 天暂无记录' }}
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
                height: `${Math.max(item.characters > 0 ? 4 : 1, (item.characters / hourlyMax) * 112)}px`,
              }"
              :title="`${item.hour}:00 ${formatNumber(item.characters)} 字 · ${formatReadingDuration(item.seconds)}`"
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
        <h2 class="text-sm font-medium">码字活动</h2>
        <span class="text-[11px] text-ink/35">近一年共 {{ formatNumber(heatmapTotal) }} 字</span>
      </div>

      <div class="mt-4 overflow-x-auto pb-1">
        <div class="mx-auto w-fit min-w-[760px]">
          <div
            class="mb-1 grid gap-[2px] text-[9px] text-ink/35"
            :style="{ gridTemplateColumns: `repeat(${heatmap.length}, 10px)` }"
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
            <div class="mr-1 flex flex-col gap-[2px] text-[9px] leading-[10px] text-ink/30">
              <span v-for="day in ['一', '二', '三', '四', '五', '六', '日']" :key="day">{{ day }}</span>
            </div>
            <div class="flex gap-[2px]">
              <div v-for="(week, index) in heatmap" :key="index" class="flex flex-col gap-[2px]">
                <span
                  v-for="day in week"
                  :key="day.date"
                  class="h-[10px] w-[10px] rounded-[2px]"
                  :class="heatClass(day.characters)"
                  :title="`${day.date} ${formatNumber(day.characters)} 字 · ${formatReadingDuration(day.seconds)}`"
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
          <h2 class="text-sm font-medium">码字日历</h2>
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
            :title="cell ? `${cell.date} ${formatNumber(cell.characters)} 字 · ${formatReadingDuration(cell.seconds)}` : ''"
          >
            <template v-if="cell">
              <span class="text-[10px] tabular-nums text-ink/60">{{ cell.day }}</span>
              <span
                v-if="cell.characters > 0"
                class="mt-auto rounded px-1 text-[9px] tabular-nums text-ink/55"
                :class="heatClass(cell.characters)"
              >
                {{ formatCompactNumber(cell.characters) }} 字
              </span>
            </template>
          </div>
        </div>
        <p class="mt-2 text-[11px] text-ink/35">本月共 {{ formatNumber(calendarTotal) }} 字</p>
      </section>

      <section class="space-y-3">
        <div class="grid gap-3 sm:grid-cols-2">
          <article class="rounded-xl border border-line bg-surface/60 p-4">
            <p class="text-[11px] text-ink/40">当前连续</p>
            <p class="mt-1 text-xl font-semibold tabular-nums">{{ stats.streakDays }} 天</p>
            <p class="mt-1 text-[11px] text-ink/35">今天未写时从昨天起算</p>
          </article>
          <article class="rounded-xl border border-line bg-surface/60 p-4">
            <p class="text-[11px] text-ink/40">最长连续</p>
            <p class="mt-1 text-xl font-semibold tabular-nums">{{ stats.longestStreakDays }} 天</p>
            <p class="mt-1 text-[11px] text-ink/35">近一年记录</p>
          </article>
          <article class="rounded-xl border border-line bg-surface/60 p-4">
            <p class="text-[11px] text-ink/40">活跃天数</p>
            <p class="mt-1 text-xl font-semibold tabular-nums">{{ stats.activeDays }} 天</p>
            <p class="mt-1 text-[11px] text-ink/35">有码字记录的日期</p>
          </article>
          <article class="rounded-xl border border-line bg-surface/60 p-4">
            <p class="text-[11px] text-ink/40">日均</p>
            <p class="mt-1 text-xl font-semibold tabular-nums">
              {{ formatNumber(stats.averagePerActiveDayCharacters) }}
            </p>
            <p class="mt-1 text-[11px] text-ink/35">按活跃天数计算</p>
          </article>
        </div>

        <div class="rounded-xl border border-line bg-surface/60 p-4">
          <h2 class="text-sm font-medium">全部时间</h2>
          <div class="mt-3 grid grid-cols-2 gap-3">
            <div>
              <p class="text-[11px] text-ink/40">码字时长</p>
              <p class="mt-0.5 text-lg font-semibold tabular-nums">{{ formatReadingDuration(stats.totalSeconds) }}</p>
            </div>
            <div>
              <p class="text-[11px] text-ink/40">平均速度</p>
              <p class="mt-0.5 text-lg font-semibold tabular-nums">{{ formatWritingSpeed(stats.writingSpeed) }}</p>
            </div>
            <div>
              <p class="text-[11px] text-ink/40">累计码字</p>
              <p class="mt-0.5 text-lg font-semibold tabular-nums">{{ formatNumber(stats.totalCharacters) }}</p>
            </div>
            <div>
              <p class="text-[11px] text-ink/40">全部作品字数</p>
              <p class="mt-0.5 text-lg font-semibold tabular-nums">{{ formatNumber(stats.currentWords) }}</p>
            </div>
            <div>
              <p class="text-[11px] text-ink/40">码字会话</p>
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
      <div class="flex items-baseline justify-between gap-3">
        <h2 class="text-sm font-medium">字数统计</h2>
        <span class="text-[11px] text-ink/35">按当前章节字数排序</span>
      </div>
      <div v-if="stats.workStats.length === 0" class="mt-3 text-xs text-ink/40">
        还没有作品记录。
      </div>
      <ul v-else class="mt-3 grid gap-4 xl:grid-cols-2 2xl:grid-cols-3">
        <li v-for="work in stats.workStats" :key="work.workId" class="space-y-1.5">
          <div class="flex items-center justify-between gap-3">
            <RouterLink
              :to="{ name: 'writer-work', params: { workId: work.workId } }"
              class="min-w-0 truncate text-sm text-ink/75 transition hover:text-accent"
            >
              {{ work.title }}
            </RouterLink>
            <span class="shrink-0 text-xs tabular-nums text-ink/45">
              {{ formatNumber(work.wordCount) }} 字
            </span>
          </div>
          <div class="h-1.5 overflow-hidden rounded-full bg-surface-muted">
            <div
              class="h-full rounded-full bg-accent/70"
              :style="{ width: `${(work.wordCount / maxWorkWords) * 100}%` }"
            ></div>
          </div>
          <p class="text-[10px] text-ink/35">
            累计码字 {{ formatNumber(work.characters) }} 字
            <span v-if="work.seconds > 0"> · {{ formatReadingDuration(work.seconds) }}</span>
            <span v-if="work.sessions > 0"> · {{ work.sessions }} 次</span>
            <span v-if="work.lastWrittenAt"> · {{ formatDateTime(work.lastWrittenAt) }}</span>
          </p>
        </li>
      </ul>
    </section>

    <p class="text-[11px] leading-5 text-ink/35">
      码字统计从本版本开始累计：只在编辑器内产生实际新增字数时计时，隐藏窗口与超过 2 分钟的空档不计入；
      每 60 秒或离开写作页时写入一次会话。作品字数为当前未删除章节的实时字数。
    </p>
  </div>
</template>
