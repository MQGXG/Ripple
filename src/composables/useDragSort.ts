import { getCurrentInstance, onBeforeUnmount, ref, type ComputedRef, type Ref } from 'vue'

export interface UseDragSortOptions<T> {
  /** 当前列表数据；只读访问，排序结果通过 onReorder 交给调用方。 */
  items: Ref<T[]> | ComputedRef<T[]>
  /** 列表项稳定 ID，用于跨 render 保持拖拽状态。 */
  getId: (item: T) => string
  /** 作用域标识，例如 documents:work:<id>:folder:<id>；可传函数以读取最新状态。 */
  scope: string | (() => string)
  /** 返回 false 的项不可拖拽。 */
  canDrag?: (item: T) => boolean
  /** 拖拽移动时回调，供调用方做边缘自动滚动等增强。 */
  onDragMove?: (event: PointerEvent) => void
  /** 只返回新的顺序，持久化与失败回滚由调用方负责。 */
  onReorder: (orderedIds: string[], scope: string) => void | Promise<void>
}

const DRAG_THRESHOLD = 5

/**
 * 通用列表拖拽排序（指针事件实现）。
 *
 * Tauri 在 Windows 上启用原生文件拖放时会拦截 WebView2 的 HTML5 拖拽事件，
 * 因此这里改用 pointerdown / pointermove / pointerup，桌面端与浏览器行为一致。
 * 每个列表实例独立维护 draggingId / overId，不同列表之间不会互相响应。
 */
export function useDragSort<T>(options: UseDragSortOptions<T>) {
  const draggingId = ref<string | null>(null)
  const overId = ref<string | null>(null)

  let active = false
  let started = false
  let pendingItem: T | null = null
  let startX = 0
  let startY = 0
  let previousUserSelect = ''
  let previousCursor = ''

  function canDrag(item: T): boolean {
    return options.canDrag ? options.canDrag(item) : true
  }

  function itemIdAtPoint(x: number, y: number): string | null {
    const target = document.elementFromPoint?.(x, y)
    const host = target?.closest<HTMLElement>('[data-drag-sort-id]')
    const id = host?.dataset.dragSortId
    if (!id) return null

    return options.items.value.some((item) => options.getId(item) === id) ? id : null
  }

  function restoreDocumentStyles(): void {
    if (!started) return
    document.documentElement.style.userSelect = previousUserSelect
    document.body.style.cursor = previousCursor
  }

  function detach(): void {
    window.removeEventListener('pointermove', onPointerMove)
    window.removeEventListener('pointerup', onPointerUp)
    window.removeEventListener('pointercancel', onPointerCancel)
  }

  function reset(): void {
    detach()
    restoreDocumentStyles()
    active = false
    started = false
    pendingItem = null
    draggingId.value = null
    overId.value = null
  }

  function onPointerMove(event: PointerEvent): void {
    if (!active || !pendingItem) return

    if (!started) {
      const moved = Math.hypot(event.clientX - startX, event.clientY - startY)
      if (moved < DRAG_THRESHOLD) return
      if (!canDrag(pendingItem)) return

      started = true
      draggingId.value = options.getId(pendingItem)
      previousUserSelect = document.documentElement.style.userSelect
      previousCursor = document.body.style.cursor
      document.documentElement.style.userSelect = 'none'
      document.body.style.cursor = 'grabbing'
    }

    event.preventDefault()
    const targetId = itemIdAtPoint(event.clientX, event.clientY)
    overId.value = targetId && targetId !== draggingId.value ? targetId : null
    options.onDragMove?.(event)
  }

  function suppressNextClick(): void {
    const stop = (event: MouseEvent) => {
      event.preventDefault()
      event.stopPropagation()
      window.removeEventListener('click', stop, true)
    }
    window.addEventListener('click', stop, true)
    window.setTimeout(() => window.removeEventListener('click', stop, true), 0)
  }

  function onPointerUp(): void {
    if (!active) return

    const sourceId = draggingId.value
    const targetId = overId.value
    const moved = started
    reset()

    if (!moved) return
    suppressNextClick()

    if (!sourceId || !targetId || sourceId === targetId) return

    const orderedIds = options.items.value.map((item) => options.getId(item))
    const from = orderedIds.indexOf(sourceId)
    const to = orderedIds.indexOf(targetId)
    if (from < 0 || to < 0) return

    orderedIds.splice(from, 1)
    orderedIds.splice(to, 0, sourceId)
    const scope = typeof options.scope === 'function' ? options.scope() : options.scope
    void options.onReorder(orderedIds, scope)
  }

  function onPointerCancel(): void {
    reset()
  }

  function onPointerDown(event: PointerEvent, item: T): void {
    if (event.button !== 0) return
    const target = event.target as HTMLElement | null
    if (target?.closest('input, textarea, select, [contenteditable="true"]')) return

    active = true
    started = false
    pendingItem = item
    startX = event.clientX
    startY = event.clientY
    window.addEventListener('pointermove', onPointerMove)
    window.addEventListener('pointerup', onPointerUp)
    window.addEventListener('pointercancel', onPointerCancel)
  }

  if (getCurrentInstance()) onBeforeUnmount(reset)

  return { draggingId, overId, onPointerDown, reset }
}
