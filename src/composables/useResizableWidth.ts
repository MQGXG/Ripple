import { onBeforeUnmount, ref } from 'vue'

export interface ResizableWidthOptions {
  /** localStorage 键，用于记住用户上次拖拽后的宽度。 */
  storageKey: string
  defaultWidth: number
  min: number
  max: number
  /** 侧栏在窗口左侧时向右拖变宽，在右侧时向左拖变宽。 */
  side: 'left' | 'right'
  /** 键盘方向键每次调整的像素。 */
  step?: number
}

export function clampSidebarWidth(value: number, min: number, max: number): number {
  if (!Number.isFinite(value)) return min
  return Math.min(max, Math.max(min, Math.round(value)))
}

export function readSidebarWidth(
  storageKey: string,
  fallback: number,
  min: number,
  max: number,
): number {
  try {
    const raw = window.localStorage.getItem(storageKey)
    const parsed = raw === null ? Number.NaN : Number(raw)
    return Number.isFinite(parsed) ? clampSidebarWidth(parsed, min, max) : fallback
  } catch {
    return fallback
  }
}

export function writeSidebarWidth(storageKey: string, width: number): void {
  try {
    window.localStorage.setItem(storageKey, String(width))
  } catch {
    // 隐私模式或存储不可用时只在本次会话生效。
  }
}

/**
 * 可拖拽横向拉伸的侧栏宽度状态。
 * 宽度在 [min, max] 内收敛并写入 localStorage；指针拖拽与方向键共用同一套钳制逻辑。
 */
export function useResizableWidth(options: ResizableWidthOptions) {
  const { storageKey, defaultWidth, min, max, side, step = 16 } = options
  const width = ref(readSidebarWidth(storageKey, defaultWidth, min, max))
  const resizing = ref(false)

  let startX = 0
  let startWidth = width.value
  let active = false

  function setWidth(next: number): number {
    width.value = clampSidebarWidth(next, min, max)
    return width.value
  }

  function persist(): void {
    writeSidebarWidth(storageKey, width.value)
  }

  function onPointerMove(event: PointerEvent): void {
    if (!active) return
    const delta = event.clientX - startX
    setWidth(side === 'left' ? startWidth + delta : startWidth - delta)
  }

  function stopResize(): void {
    if (!active) return

    active = false
    resizing.value = false
    persist()
    window.removeEventListener('pointermove', onPointerMove)
    window.removeEventListener('pointerup', stopResize)
    window.removeEventListener('pointercancel', stopResize)
  }

  function onPointerDown(event: PointerEvent): void {
    if (event.button !== undefined && event.button !== 0) return

    event.preventDefault()
    active = true
    resizing.value = true
    startX = event.clientX
    startWidth = width.value
    window.addEventListener('pointermove', onPointerMove)
    window.addEventListener('pointerup', stopResize)
    window.addEventListener('pointercancel', stopResize)
  }

  /** direction：-1 为向左移动手柄，+1 为向右移动手柄。 */
  function onNudge(direction: -1 | 1): void {
    const delta = side === 'left' ? direction : -direction
    setWidth(width.value + delta * step)
    persist()
  }

  onBeforeUnmount(stopResize)

  return { width, resizing, setWidth, onPointerDown, onNudge }
}
