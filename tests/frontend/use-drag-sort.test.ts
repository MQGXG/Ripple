import { describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'

import { useDragSort } from '@/composables/useDragSort'

interface Item {
  id: string
}

function dragEvent() {
  return {
    preventDefault: vi.fn(),
    dataTransfer: {
      effectAllowed: '',
      dropEffect: '',
      setData: vi.fn(),
    },
  } as unknown as DragEvent
}

function setup() {
  const items = ref<Item[]>([{ id: 'a' }, { id: 'b' }, { id: 'c' }])
  const onReorder = vi.fn()
  const sort = useDragSort<Item>({
    items,
    getId: (item) => item.id,
    scope: 'test:scope',
    onReorder,
  })

  return { items, onReorder, sort }
}

describe('useDragSort', () => {
  it('拖到目标位置后只派发新顺序，不直接修改列表', () => {
    const { items, onReorder, sort } = setup()
    const event = dragEvent()

    sort.onDragStart(event, items.value[0])
    expect(sort.draggingId.value).toBe('a')
    expect(event.dataTransfer?.setData).toHaveBeenCalledWith('text/plain', 'a')

    sort.onDragOver(dragEvent(), items.value[2])
    expect(sort.overId.value).toBe('c')

    sort.onDrop(dragEvent(), items.value[2])

    expect(onReorder).toHaveBeenCalledWith(['b', 'c', 'a'], 'test:scope')
    expect(items.value.map((item) => item.id)).toEqual(['a', 'b', 'c'])
    expect(sort.draggingId.value).toBeNull()
    expect(sort.overId.value).toBeNull()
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

    sort.onDragStart(dragEvent(), items.value[0])
    const otherOver = dragEvent()
    other.onDragOver(otherOver, otherItems.value[1])

    expect(other.overId.value).toBeNull()
    expect(otherOver.preventDefault).not.toHaveBeenCalled()

    other.onDrop(dragEvent(), otherItems.value[1])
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

    sort.onDragStart(dragEvent(), items.value[0])
    expect(sort.draggingId.value).toBeNull()

    sort.onDrop(dragEvent(), items.value[1])
    expect(onReorder).not.toHaveBeenCalled()
  })

  it('拖到自身位置不触发排序', () => {
    const { items, onReorder, sort } = setup()

    sort.onDragStart(dragEvent(), items.value[1])
    sort.onDrop(dragEvent(), items.value[1])

    expect(onReorder).not.toHaveBeenCalled()
  })

  it('离开目标项时清除高亮', () => {
    const { items, sort } = setup()

    sort.onDragStart(dragEvent(), items.value[0])
    sort.onDragOver(dragEvent(), items.value[2])
    expect(sort.overId.value).toBe('c')

    sort.onDragLeave(items.value[2])
    expect(sort.overId.value).toBeNull()

    sort.onDragEnd()
    expect(sort.draggingId.value).toBeNull()
  })
})
