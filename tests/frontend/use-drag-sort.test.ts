import { afterEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'

import { useDragSort } from '@/composables/useDragSort'

interface Item {
  id: string
}

function pointerEvent(init: { clientX?: number; clientY?: number; button?: number } = {}) {
  return new MouseEvent('pointerdown', {
    bubbles: true,
    button: init.button ?? 0,
    clientX: init.clientX ?? 0,
    clientY: init.clientY ?? 0,
  }) as unknown as PointerEvent
}

function pointerMove(clientX: number, clientY: number) {
  return new MouseEvent('pointermove', { bubbles: true, clientX, clientY })
}

function pointerUp() {
  return new MouseEvent('pointerup', { bubbles: true })
}

function stubElementFromPoint(id: string | null) {
  const target = document.createElement('div')
  target.dataset.dragSortId = id ?? ''
  Object.defineProperty(document, 'elementFromPoint', {
    configurable: true,
    value: vi.fn(() => (id ? target : null)),
  })
  return target
}

function setup() {
  const items = ref<Item[]>([{ id: 'a' }, { id: 'b' }, { id: 'c' }])
  const onReorder = vi.fn()
  const onDragMove = vi.fn()
  const sort = useDragSort<Item>({
    items,
    getId: (item) => item.id,
    scope: 'test:scope',
    onReorder,
    onDragMove,
  })

  return { items, onReorder, onDragMove, sort }
}

describe('useDragSort 指针拖拽', () => {
  afterEach(() => {
    vi.restoreAllMocks()
    delete (document as unknown as { elementFromPoint?: unknown }).elementFromPoint
    document.documentElement.style.userSelect = ''
    document.body.style.cursor = ''
  })

  it('拖到目标位置后只派发新顺序，不直接修改列表', () => {
    const { items, onReorder, onDragMove, sort } = setup()
    stubElementFromPoint('c')

    sort.onPointerDown(pointerEvent({ clientX: 10, clientY: 10 }), items.value[0])
    window.dispatchEvent(pointerMove(30, 30))
    expect(sort.draggingId.value).toBe('a')
    expect(sort.overId.value).toBe('c')
    expect(onDragMove).toHaveBeenCalled()

    window.dispatchEvent(pointerMove(40, 40))
    window.dispatchEvent(pointerUp())

    expect(onReorder).toHaveBeenCalledWith(['b', 'c', 'a'], 'test:scope')
    expect(items.value.map((item) => item.id)).toEqual(['a', 'b', 'c'])
    expect(sort.draggingId.value).toBeNull()
    expect(sort.overId.value).toBeNull()
  })

  it('单纯点击没有移动阈值时不触发排序', () => {
    const { onReorder, sort } = setup()
    stubElementFromPoint('c')

    sort.onPointerDown(pointerEvent({ clientX: 10, clientY: 10 }), { id: 'a' })
    window.dispatchEvent(pointerMove(11, 11))
    window.dispatchEvent(pointerUp())

    expect(sort.draggingId.value).toBeNull()
    expect(onReorder).not.toHaveBeenCalled()
  })

  it('不同列表实例互不响应', () => {
    const { items, sort } = setup()
    const otherItems = ref<Item[]>([{ id: 'x' }, { id: 'y' }])
    const otherReorder = vi.fn()
    const other = useDragSort<Item>({
      items: otherItems,
      getId: (item) => item.id,
      scope: 'other:scope',
      onReorder: otherReorder,
    })
    stubElementFromPoint('y')

    sort.onPointerDown(pointerEvent({ clientX: 10, clientY: 10 }), items.value[0])
    window.dispatchEvent(pointerMove(30, 30))
    expect(other.overId.value).toBeNull()
    window.dispatchEvent(pointerUp())
    expect(otherReorder).not.toHaveBeenCalled()
  })

  it('canDrag 为 false 时不进入拖拽状态', () => {
    const items = ref<Item[]>([{ id: 'a' }, { id: 'b' }])
    const onReorder = vi.fn()
    const sort = useDragSort<Item>({
      items,
      getId: (item) => item.id,
      scope: 'locked',
      canDrag: () => false,
      onReorder,
    })
    stubElementFromPoint('b')

    sort.onPointerDown(pointerEvent({ clientX: 10, clientY: 10 }), items.value[0])
    window.dispatchEvent(pointerMove(30, 30))
    window.dispatchEvent(pointerUp())

    expect(sort.draggingId.value).toBeNull()
    expect(onReorder).not.toHaveBeenCalled()
  })

  it('拖回自身位置不触发排序', () => {
    const { onReorder, sort } = setup()
    stubElementFromPoint('b')

    sort.onPointerDown(pointerEvent({ clientX: 10, clientY: 10 }), { id: 'b' })
    window.dispatchEvent(pointerMove(30, 30))
    window.dispatchEvent(pointerUp())

    expect(onReorder).not.toHaveBeenCalled()
  })

  it('拖拽结束后恢复文档样式并拦截紧随其后的点击', () => {
    const { sort, items } = setup()
    stubElementFromPoint('c')
    const click = vi.fn()
    document.addEventListener('click', click)

    sort.onPointerDown(pointerEvent({ clientX: 10, clientY: 10 }), items.value[0])
    window.dispatchEvent(pointerMove(30, 30))
    expect(document.documentElement.style.userSelect).toBe('none')
    window.dispatchEvent(pointerUp())

    expect(document.documentElement.style.userSelect).toBe('')
    const event = new MouseEvent('click', { bubbles: true, cancelable: true })
    document.body.dispatchEvent(event)
    expect(click).not.toHaveBeenCalled()
    expect(event.defaultPrevented).toBe(true)
    document.removeEventListener('click', click)
  })
})
