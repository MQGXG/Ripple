import { ref, type ComputedRef, type Ref } from 'vue'

export interface UseDragSortOptions<T> {
  /** 当前列表数据；只读访问，排序结果通过 onReorder 交给调用方。 */
  items: Ref<T[]> | ComputedRef<T[]>
  /** 列表项稳定 ID，用于跨 render 保持拖拽状态。 */
  getId: (item: T) => string
  /** 作用域标识，例如 documents:work:<id>:folder:<id>；可传函数以读取最新状态。 */
  scope: string | (() => string)
  /** 返回 false 的项不可拖拽。 */
  canDrag?: (item: T) => boolean
  /** 只返回新的顺序，持久化与失败回滚由调用方负责。 */
  onReorder: (orderedIds: string[], scope: string) => void | Promise<void>
}

/**
 * 通用列表拖拽排序。
 *
 * 每个列表实例独立维护 draggingId / overId，因此不同列表之间不会互相响应。
 * 跨列表拖拽（例如把章节拖进另一个文件夹）不属于本方法，需要单独的移动语义。
 */
export function useDragSort<T>(options: UseDragSortOptions<T>) {
  const draggingId = ref<string | null>(null)
  const overId = ref<string | null>(null)

  function canDrag(item: T): boolean {
    return options.canDrag ? options.canDrag(item) : true
  }

  function onDragStart(event: DragEvent, item: T): void {
    if (!canDrag(item)) return

    draggingId.value = options.getId(item)
    overId.value = null

    if (event.dataTransfer) {
      event.dataTransfer.effectAllowed = 'move'
      event.dataTransfer.setData('text/plain', draggingId.value)
    }
  }

  function onDragOver(event: DragEvent, item: T): void {
    if (!draggingId.value || !canDrag(item)) return

    const targetId = options.getId(item)
    if (targetId === draggingId.value) return

    event.preventDefault()
    overId.value = targetId

    if (event.dataTransfer) event.dataTransfer.dropEffect = 'move'
  }

  function onDragLeave(item: T): void {
    if (overId.value === options.getId(item)) overId.value = null
  }

  function onDrop(event: DragEvent, target: T): void {
    event.preventDefault()

    const sourceId = draggingId.value
    const targetId = options.getId(target)
    reset()

    if (!sourceId || sourceId === targetId) return

    const orderedIds = options.items.value.map((item) => options.getId(item))
    const from = orderedIds.indexOf(sourceId)
    const to = orderedIds.indexOf(targetId)

    if (from < 0 || to < 0) return

    orderedIds.splice(from, 1)
    orderedIds.splice(to, 0, sourceId)
    const scope = typeof options.scope === 'function' ? options.scope() : options.scope
    void options.onReorder(orderedIds, scope)
  }

  function onDragEnd(): void {
    reset()
  }

  function reset(): void {
    draggingId.value = null
    overId.value = null
  }

  return { draggingId, overId, onDragStart, onDragOver, onDragLeave, onDrop, onDragEnd, reset }
}
