import { onUnmounted, ref } from 'vue'

const BASE_PX_PER_SEC = 20
const MIN_SPEED = 0.5
const MAX_SPEED = 3
const SPEED_STEP = 0.5
const MAX_FRAME_MS = 100
const STALL_MS = 800

export const autoScrollLimits = {
  min: MIN_SPEED,
  max: MAX_SPEED,
  step: SPEED_STEP,
}

export function normalizeAutoScrollSpeed(value: unknown): number {
  if (typeof value !== 'number' || !Number.isFinite(value)) return 1
  const clamped = Math.min(MAX_SPEED, Math.max(MIN_SPEED, value))
  return Number((Math.round(clamped / SPEED_STEP) * SPEED_STEP).toFixed(1))
}

export interface AutoScrollOptions {
  getElement: () => HTMLElement | null
  onReachEnd: () => Promise<boolean> | boolean
  initialSpeed: number
  onSpeedChange?: (speed: number) => void
}

/**
 * 按像素/秒推进的自动滚动。使用 rAF + 子像素余数补偿，
 * 到达容器底部后交给 onReachEnd 决定是否续章。
 */
export function useAutoScroll(options: AutoScrollOptions) {
  const active = ref(false)
  const paused = ref(false)
  const speed = ref(normalizeAutoScrollSpeed(options.initialSpeed))

  let frame = 0
  let lastTime = 0
  let residual = 0
  let stalledSince = 0
  let advancing = false

  function setSpeed(value: number): void {
    speed.value = normalizeAutoScrollSpeed(value)
    options.onSpeedChange?.(speed.value)

    if (active.value) {
      lastTime = performance.now()
      stalledSince = 0
    }
  }

  function adjustSpeed(direction: 1 | -1): void {
    setSpeed(speed.value + direction * SPEED_STEP)
  }

  function tick(now: number): void {
    if (!active.value) return

    frame = requestAnimationFrame(tick)

    const element = options.getElement()

    if (!element) {
      stop()
      return
    }

    if (paused.value || advancing) {
      lastTime = now
      return
    }

    const elapsed = lastTime === 0 ? 16 : Math.min(now - lastTime, MAX_FRAME_MS)
    lastTime = now

    const delta = (BASE_PX_PER_SEC * speed.value * elapsed) / 1000 + residual
    const whole = Math.trunc(delta)
    residual = delta - whole

    if (whole === 0) return

    const before = element.scrollTop
    element.scrollTop = before + whole
    const moved = element.scrollTop - before

    if (moved !== 0) {
      stalledSince = 0
      return
    }

    if (stalledSince === 0) {
      stalledSince = now
      return
    }

    if (now - stalledSince < STALL_MS) return

    stalledSince = 0
    advancing = true

    Promise.resolve(options.onReachEnd())
      .then((advanced) => {
        advancing = false

        if (!advanced) {
          stop()
          return
        }

        lastTime = performance.now()
      })
      .catch(() => {
        advancing = false
        stop()
      })
  }

  function start(): void {
    if (active.value) return

    const element = options.getElement()

    if (!element) return

    active.value = true
    paused.value = false
    residual = 0
    stalledSince = 0
    lastTime = performance.now()
    frame = requestAnimationFrame(tick)
  }

  function stop(): void {
    if (frame) cancelAnimationFrame(frame)

    frame = 0
    active.value = false
    paused.value = false
    advancing = false
    stalledSince = 0
  }

  function pause(): void {
    if (!active.value) return

    paused.value = true
    lastTime = performance.now()
  }

  function resume(): void {
    if (!active.value) return

    paused.value = false
    lastTime = performance.now()
    stalledSince = 0
  }

  function toggle(): void {
    if (!active.value) {
      start()
      return
    }

    if (paused.value) resume()
    else pause()
  }

  onUnmounted(stop)

  return {
    active,
    paused,
    speed,
    start,
    stop,
    pause,
    resume,
    toggle,
    setSpeed,
    adjustSpeed,
  }
}
