<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'

const props = withDefaults(
  defineProps<{
    open: boolean
    todayWords: number
    goal: number
    sessionWords: number
    sessionFocusSeconds: number
    sessionIdleSeconds: number
    streakDays?: number
    loading?: boolean
  }>(),
  {
    streakDays: 0,
    loading: false,
  },
)

const emit = defineEmits<{
  close: []
  editGoal: []
}>()

const RING_RADIUS = 70
const RING_CIRCUMFERENCE = 2 * Math.PI * RING_RADIUS

const DRAG_MARGIN = 8

const root = ref<HTMLElement | null>(null)
const position = ref<{ left: number; top: number } | null>(null)
const dragging = ref(false)

let dragOffset = { x: 0, y: 0 }

const cardStyle = computed(() =>
  position.value
    ? { left: `${position.value.left}px`, top: `${position.value.top}px` }
    : undefined,
)

const progress = computed(() => {
  if (props.goal <= 0) return 0
  return Math.min(1, props.todayWords / props.goal)
})
const percent = computed(() => {
  if (props.goal <= 0) return 0
  return Math.round((props.todayWords / props.goal) * 100)
})
const ringOffset = computed(() => RING_CIRCUMFERENCE * (1 - progress.value))
const reached = computed(() => props.todayWords >= props.goal && props.goal > 0)
const remaining = computed(() => Math.max(0, props.goal - props.todayWords))
const exceeded = computed(() => Math.max(0, props.todayWords - props.goal))
const speed = computed(() => {
  if (props.sessionFocusSeconds < 60) return 0
  return Math.round((props.sessionWords / props.sessionFocusSeconds) * 3600)
})

const message = computed(() => {
  if (props.loading && props.todayWords === 0) return '正在同步今日数据…'
  if (reached.value) return `今日计划已达成，超额 ${formatCount(exceeded.value)} 字`
  if (props.todayWords === 0) return '今天还没有落笔，从第一个字开始'
  return `还差 ${formatCount(remaining.value)} 字达成今日计划`
})

function formatCount(value: number): string {
  return value.toLocaleString('zh-CN')
}

function formatDuration(totalSeconds: number): string {
  const seconds = Math.max(0, Math.floor(totalSeconds))
  const hours = Math.floor(seconds / 3600)
  const minutes = Math.floor((seconds % 3600) / 60)
  const rest = seconds % 60

  return [hours, minutes, rest].map((item) => String(item).padStart(2, '0')).join(':')
}

/** 拖动后的位置必须完整落在主窗口内，避免卡片被拖出可视区域。 */
function clampPosition(left: number, top: number): { left: number; top: number } {
  const element = root.value
  const width = element?.offsetWidth || 360
  const height = element?.offsetHeight || 420
  const maxLeft = Math.max(DRAG_MARGIN, window.innerWidth - width - DRAG_MARGIN)
  const maxTop = Math.max(DRAG_MARGIN, window.innerHeight - height - DRAG_MARGIN)

  return {
    left: Math.min(Math.max(left, DRAG_MARGIN), maxLeft),
    top: Math.min(Math.max(top, DRAG_MARGIN), maxTop),
  }
}

function onHeaderPointerDown(event: PointerEvent) {
  // 关闭等按钮保持原有点击行为，不触发拖动。
  if ((event.target as Element | null)?.closest('button')) return

  const element = root.value
  if (!element) return

  const rect = element.getBoundingClientRect()
  dragOffset = { x: event.clientX - rect.left, y: event.clientY - rect.top }
  position.value = clampPosition(rect.left, rect.top)
  dragging.value = true

  window.addEventListener('pointermove', onDragMove)
  window.addEventListener('pointerup', stopDrag)
  window.addEventListener('pointercancel', stopDrag)
  event.preventDefault()
}

function onDragMove(event: PointerEvent) {
  if (!dragging.value) return

  position.value = clampPosition(event.clientX - dragOffset.x, event.clientY - dragOffset.y)
}

function stopDrag() {
  dragging.value = false
  window.removeEventListener('pointermove', onDragMove)
  window.removeEventListener('pointerup', stopDrag)
  window.removeEventListener('pointercancel', stopDrag)
}

/** 双击标题栏回到默认的底部居中位置。 */
function resetPosition() {
  position.value = null
}

function keepInsideViewport() {
  if (!position.value) return

  position.value = clampPosition(position.value.left, position.value.top)
}

watch(
  () => props.open,
  async (open) => {
    if (!open) {
      stopDrag()
      return
    }

    await nextTick()
    keepInsideViewport()
  },
)

function onPointerDown(event: PointerEvent) {
  if (!props.open) return

  const target = event.target as Node | null
  if (target && root.value?.contains(target)) return
  // 状态栏入口自己负责开关，点它不触发“点外部关闭”。
  if (target instanceof Element && target.closest('[data-daily-goal-trigger]')) return
  // 目标设置弹窗叠在卡片之上时，点弹窗不应收起卡片。
  if (target instanceof Element && target.closest('[data-daily-goal-dialog]')) return

  emit('close')
}

function onKeydown(event: KeyboardEvent) {
  if (event.key !== 'Escape' || !props.open) return
  // 设置弹窗打开时由弹窗自己处理 Esc，避免两层一起关闭。
  if (document.querySelector('[data-daily-goal-dialog]')) return

  emit('close')
}

onMounted(() => {
  document.addEventListener('pointerdown', onPointerDown)
  document.addEventListener('keydown', onKeydown)
  window.addEventListener('resize', keepInsideViewport)
})

onBeforeUnmount(() => {
  stopDrag()
  document.removeEventListener('pointerdown', onPointerDown)
  document.removeEventListener('keydown', onKeydown)
  window.removeEventListener('resize', keepInsideViewport)
})
</script>

<template>
  <Teleport to="body">
    <div v-if="open" class="pointer-events-none fixed inset-0 z-[65]">
      <section
        ref="root"
        class="pointer-events-auto fixed max-h-[calc(100vh-16px)] w-[min(360px,calc(100vw-32px))] overflow-y-auto rounded-2xl border border-line bg-canvas/95 p-4 shadow-xl backdrop-blur"
        :class="{ 'bottom-10 left-1/2 -translate-x-1/2': !position, 'select-none': dragging }"
        :style="cardStyle"
        role="dialog"
        aria-label="码字记录"
      >
        <header
          class="flex select-none items-center justify-between touch-none"
          :class="dragging ? 'cursor-grabbing' : 'cursor-move'"
          data-daily-goal-handle
          title="拖动移动卡片，双击回到默认位置"
          @pointerdown="onHeaderPointerDown"
          @dblclick="resetPosition"
        >
          <h2 class="text-sm font-semibold tracking-wide text-ink">码字记录</h2>
          <button
            type="button"
            class="rounded px-1.5 py-0.5 text-lg leading-none text-ink/40 transition hover:bg-surface-muted hover:text-ink"
            title="关闭"
            aria-label="关闭码字记录"
            @click="emit('close')"
          >
            ×
          </button>
        </header>

        <div class="mt-2 flex flex-col items-center">
          <div class="relative h-40 w-40">
            <svg class="h-full w-full -rotate-90" viewBox="0 0 160 160" aria-hidden="true">
              <circle
                cx="80"
                cy="80"
                :r="RING_RADIUS"
                fill="none"
                stroke="currentColor"
                stroke-width="10"
                class="text-line"
              />
              <circle
                cx="80"
                cy="80"
                :r="RING_RADIUS"
                fill="none"
                stroke="currentColor"
                stroke-width="10"
                stroke-linecap="round"
                class="text-accent transition-[stroke-dashoffset] duration-500"
                :stroke-dasharray="RING_CIRCUMFERENCE"
                :stroke-dashoffset="ringOffset"
              />
            </svg>

            <div class="absolute inset-0 flex flex-col items-center justify-center">
              <strong class="text-3xl font-semibold tabular-nums tracking-tight text-ink">
                {{ formatCount(todayWords) }}
              </strong>
              <span class="mt-0.5 text-[11px] text-ink/45">今日已写</span>
              <span
                class="mt-1 rounded-full px-2 py-0.5 text-[11px] font-medium"
                :class="reached ? 'bg-accent/12 text-accent' : 'text-ink/50'"
              >
                {{ reached ? '已达成' : `完成 ${percent}%` }}
              </span>
            </div>
          </div>

          <div class="mt-1 flex items-center gap-1.5 text-[11px] text-ink/55">
            <span>
              今日计划
              <strong class="font-medium text-ink/75">{{ formatCount(goal) }}</strong>
              字
            </span>
            <button
              type="button"
              class="rounded px-1.5 py-0.5 text-accent transition hover:bg-accent/10"
              title="设置每日码字计划"
              @click="emit('editGoal')"
            >
              修改
            </button>
          </div>
        </div>

        <div class="mt-3 grid grid-cols-2 gap-2">
          <div class="rounded-lg border border-line/70 bg-surface-muted/60 px-3 py-2">
            <span class="text-[11px] text-ink/45">本次码字</span>
            <div class="mt-0.5 text-sm font-medium tabular-nums text-ink">
              {{ formatCount(sessionWords) }}
              <span class="text-[11px] font-normal text-ink/45">字</span>
            </div>
          </div>
          <div class="rounded-lg border border-line/70 bg-surface-muted/60 px-3 py-2">
            <span class="text-[11px] text-ink/45">码字速率</span>
            <div class="mt-0.5 text-sm font-medium tabular-nums text-ink">
              {{ formatCount(speed) }}
              <span class="text-[11px] font-normal text-ink/45">字/时</span>
            </div>
          </div>
          <div class="rounded-lg border border-line/70 bg-surface-muted/60 px-3 py-2">
            <span class="text-[11px] text-ink/45">专注时间</span>
            <div class="mt-0.5 text-sm font-medium tabular-nums text-ink">
              {{ formatDuration(sessionFocusSeconds) }}
            </div>
          </div>
          <div class="rounded-lg border border-line/70 bg-surface-muted/60 px-3 py-2">
            <span class="text-[11px] text-ink/45">空闲时间</span>
            <div class="mt-0.5 text-sm font-medium tabular-nums text-ink">
              {{ formatDuration(sessionIdleSeconds) }}
            </div>
          </div>
        </div>

        <p
          class="mt-3 text-center text-[11px]"
          :class="reached ? 'text-accent' : 'text-ink/45'"
        >
          {{ message }}
        </p>
        <p v-if="streakDays > 0" class="mt-1 text-center text-[11px] text-ink/35">
          已连续码字 {{ streakDays }} 天
        </p>
      </section>
    </div>
  </Teleport>
</template>
