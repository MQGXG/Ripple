import { ref } from 'vue'

export interface ContextMenuItem {
  id: string
  label: string
  danger?: boolean
  disabled?: boolean
  shortcut?: string
}

/**
 * 右键菜单的共享状态：只负责打开位置与菜单项，不关心业务动作。
 * 菜单渲染交给 ContextMenu.vue，业务组件在 select 事件里自行分发。
 */
export function useContextMenu() {
  const open = ref(false)
  const x = ref(0)
  const y = ref(0)
  const items = ref<ContextMenuItem[]>([])

  function openAt(event: MouseEvent, nextItems: ContextMenuItem[]): void {
    event.preventDefault()
    openAtPoint(event.clientX, event.clientY, nextItems)
  }

  function openFromElement(
    event: MouseEvent,
    nextItems: ContextMenuItem[],
    offset: { right?: number; below?: number } = {},
  ): void {
    event.preventDefault()
    const rect = (event.currentTarget as HTMLElement).getBoundingClientRect()
    openAtPoint(rect.right - (offset.right ?? 0), rect.bottom + (offset.below ?? 4), nextItems)
  }

  function openAtPoint(clientX: number, clientY: number, nextItems: ContextMenuItem[]): void {
    x.value = clientX
    y.value = clientY
    items.value = nextItems
    open.value = true
  }

  function close(): void {
    open.value = false
  }

  return { open, x, y, items, openAt, openFromElement, openAtPoint, close }
}
