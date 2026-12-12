import { readonly, ref } from 'vue'

/**
 * 应用内瞬时提示队列。
 *
 * 只承载“刚才发生了什么”的轻量反馈；页面级错误仍用 ErrorBanner，
 * 表单校验留在字段旁，保存状态留在状态栏。
 * 每个窗口（主窗 / 独立阅读窗 / 伴读窗）各自持有一份队列。
 */
export type NoticeKind = 'success' | 'info' | 'error'

export interface NoticeItem {
  id: number
  kind: NoticeKind
  message: string
  key: string | null
  duration: number
}

export interface NoticeOptions {
  /** 毫秒；0 表示常驻，需要用户手动关闭。 */
  duration?: number
  /** 相同 key 复用同一条提示，避免连续操作刷屏。 */
  key?: string
}

interface TimerState {
  timer: number
  /** 计时开始时刻（毫秒时间戳）。 */
  startedAt: number
  /** 本次计时的剩余时长，用于悬停后接着走。 */
  remaining: number
}

const DEFAULT_DURATION: Record<NoticeKind, number> = {
  success: 2500,
  info: 3000,
  error: 6000,
}

/** 同时可见的最大条数，超出后移除最早的一条。 */
const MAX_VISIBLE = 3

const items = ref<NoticeItem[]>([])
const timers = new Map<number, TimerState>()
/** 被悬停暂停的提示，记录剩余时长。 */
const remainingTimes = new Map<number, number>()
const pausedIds = new Set<number>()
let nextId = 1

function clearTimer(id: number): void {
  const state = timers.get(id)

  if (state === undefined) return

  window.clearTimeout(state.timer)
  timers.delete(id)
}

function remove(id: number): void {
  clearTimer(id)
  remainingTimes.delete(id)
  pausedIds.delete(id)
  items.value = items.value.filter((item) => item.id !== id)
}

function schedule(item: NoticeItem, remaining = item.duration): void {
  clearTimer(item.id)

  // 悬停期间复用同 key 的提示只更新文案，等鼠标离开后重新开始倒计时。
  if (pausedIds.has(item.id)) {
    remainingTimes.set(item.id, remaining)
    return
  }

  remainingTimes.delete(item.id)

  if (remaining <= 0) return

  const state: TimerState = {
    timer: 0,
    startedAt: Date.now(),
    remaining,
  }
  state.timer = window.setTimeout(() => {
    timers.delete(item.id)
    remove(item.id)
  }, remaining)
  timers.set(item.id, state)
}

function push(kind: NoticeKind, message: string, options: NoticeOptions = {}): number | null {
  const text = message.trim()

  if (!text) return null

  const duration = options.duration ?? DEFAULT_DURATION[kind]
  const key = options.key ?? null

  if (key) {
    const existing = items.value.find((item) => item.key === key)

    if (existing) {
      existing.kind = kind
      existing.message = text
      existing.duration = duration
      schedule(existing)
      return existing.id
    }
  }

  const item: NoticeItem = { id: nextId, kind, message: text, key, duration }
  nextId += 1
  items.value = [...items.value, item]

  while (items.value.length > MAX_VISIBLE) {
    // 优先挤掉其他自动消失的提示；全部常驻时再退掉最早的一条，避免刚产生的提示被立刻吞掉。
    const oldest =
      items.value.find((entry) => entry.duration > 0 && entry.id !== item.id) ??
      items.value.find((entry) => entry.id !== item.id) ??
      items.value[0]

    if (!oldest) break

    remove(oldest.id)
  }

  schedule(item)
  return item.id
}

function dismiss(id: number): void {
  remove(id)
}

function dismissByKey(key: string): void {
  for (const item of items.value.filter((entry) => entry.key === key)) {
    remove(item.id)
  }
}

/** 鼠标进入时冻结剩余时间，不重置倒计时。 */
function pause(id: number): void {
  pausedIds.add(id)

  const state = timers.get(id)

  if (state === undefined) return

  const elapsed = Date.now() - state.startedAt
  remainingTimes.set(id, Math.max(0, state.remaining - elapsed))
  window.clearTimeout(state.timer)
  timers.delete(id)
}

function resume(id: number): void {
  const item = items.value.find((entry) => entry.id === id)

  pausedIds.delete(id)

  if (!item) {
    remainingTimes.delete(id)
    return
  }

  const remaining = remainingTimes.get(id)

  if (item.duration <= 0) {
    schedule(item, 0)
    return
  }

  if (remaining !== undefined && remaining <= 0) {
    remove(id)
    return
  }

  schedule(item, remaining ?? item.duration)
}

function clear(): void {
  for (const state of timers.values()) {
    window.clearTimeout(state.timer)
  }

  timers.clear()
  remainingTimes.clear()
  pausedIds.clear()
  items.value = []
  nextId = 1
}

export const notices = readonly(items)

export const notify = {
  success(message: string, options?: NoticeOptions): number | null {
    return push('success', message, options)
  },
  info(message: string, options?: NoticeOptions): number | null {
    return push('info', message, options)
  },
  error(message: string, options?: NoticeOptions): number | null {
    return push('error', message, options)
  },
  dismiss,
  dismissByKey,
  pause,
  resume,
  clear,
}

export function noticeFor(key: string): NoticeItem | undefined {
  return items.value.find((item) => item.key === key)
}
