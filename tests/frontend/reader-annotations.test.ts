import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import type { Highlight } from '@/types/app'
import type { ReaderSelection } from '@/features/reader/services/readerAdapter'

const { list, create, updateColor, remove, createAnnotation, updateAnnotation, deleteAnnotation } =
  vi.hoisted(() => ({
    list: vi.fn(),
    create: vi.fn(),
    updateColor: vi.fn(),
    remove: vi.fn(),
    createAnnotation: vi.fn(),
    updateAnnotation: vi.fn(),
    deleteAnnotation: vi.fn(),
  }))

vi.mock('@/features/reader/services/annotations', () => ({
  listHighlights: list,
  createHighlight: create,
  updateHighlightColor: updateColor,
  deleteHighlight: remove,
  createAnnotation,
  updateAnnotation,
  deleteAnnotation,
}))

import { useReaderAnnotations } from '@/features/reader/composables/useReaderAnnotations'

function highlight(id: string, cfi = `epubcfi(${id})`): Highlight {
  return {
    id,
    bookId: 'book-1',
    locatorJson: JSON.stringify({ type: 'epub', cfi }),
    selectedText: '原文',
    color: 'yellow',
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    annotations: [],
  }
}

function selection(): ReaderSelection {
  return {
    text: '选中文本',
    locator: { type: 'epub', cfi: 'epubcfi(sel)' },
  }
}

function setup(
  mode: 'epub' | 'text' | 'pdf' = 'epub',
  current: ReaderSelection | null = null,
  confirmDelete: (message: string) => boolean = () => true,
) {
  const applyLocator = vi.fn(async () => {})
  const clearSelection = vi.fn()
  const addEpubHighlight = vi.fn()
  const removeEpubHighlight = vi.fn()
  const openHighlightsSidebar = vi.fn()

  return {
    applyLocator,
    clearSelection,
    addEpubHighlight,
    removeEpubHighlight,
    openHighlightsSidebar,
    bridge: useReaderAnnotations({
      bookId: ref('book-1'),
      mode: ref<'epub' | 'text' | 'pdf' | null>(mode),
      getSelection: () => current,
      selectionLocator: (sel) => sel.locator ?? null,
      applyLocator,
      clearSelection,
      addEpubHighlight,
      removeEpubHighlight,
      highlightFill: (color) => `fill-${color ?? 'none'}`,
      openHighlightsSidebar,
      confirmDelete,
    }),
  }
}

describe('useReaderAnnotations', () => {
  beforeEach(() => {
    list.mockReset().mockResolvedValue([highlight('h1')])
    create.mockReset().mockResolvedValue(highlight('h2', 'epubcfi(sel)'))
    updateColor.mockReset().mockResolvedValue({ ...highlight('h1'), color: 'blue' })
    remove.mockReset().mockResolvedValue(undefined)
    createAnnotation.mockReset().mockResolvedValue({
      id: 'a1',
      highlightId: 'h1',
      bookId: 'book-1',
      content: '批注',
      createdAt: '2026-01-01T00:00:00Z',
      updatedAt: '2026-01-01T00:00:00Z',
    })
    updateAnnotation.mockReset()
    deleteAnnotation.mockReset().mockResolvedValue(undefined)
  })

  it('loads highlights and renders EPUB highlights', async () => {
    const { bridge, addEpubHighlight } = setup()

    await bridge.load()

    expect(bridge.highlights.value).toHaveLength(1)
    expect(addEpubHighlight).toHaveBeenCalledWith('epubcfi(h1)', 'fill-yellow', expect.any(Function))
  })

  it('does not render highlights outside EPUB mode', async () => {
    const { bridge, addEpubHighlight } = setup('text')

    await bridge.load()

    expect(addEpubHighlight).not.toHaveBeenCalled()
  })

  it('creates a highlight from the selection and clears it', async () => {
    const { bridge, clearSelection, addEpubHighlight } = setup('epub', selection())

    const saved = await bridge.add('yellow')

    expect(create).toHaveBeenCalledWith(
      'book-1',
      JSON.stringify({ type: 'epub', cfi: 'epubcfi(sel)' }),
      '选中文本',
      'yellow',
    )
    expect(saved?.id).toBe('h2')
    expect(bridge.highlights.value.map((item) => item.id)).toEqual(['h2'])
    expect(clearSelection).toHaveBeenCalledOnce()
    expect(addEpubHighlight).toHaveBeenCalledWith('epubcfi(sel)', 'fill-yellow', expect.any(Function))
  })

  it('ignores creation without a selection', async () => {
    const { bridge } = setup('epub', null)

    const saved = await bridge.add('yellow')

    expect(saved).toBeNull()
    expect(create).not.toHaveBeenCalled()
  })

  it('opens a highlight and preloads its annotation draft', async () => {
    const { bridge, openHighlightsSidebar } = setup()
    bridge.highlights.value = [highlight('h1')]
    bridge.highlights.value[0]!.annotations = [
      {
        id: 'a1',
        highlightId: 'h1',
        bookId: 'book-1',
        content: '已有批注',
        createdAt: '2026-01-01T00:00:00Z',
        updatedAt: '2026-01-01T00:00:00Z',
      },
    ]

    bridge.openById('h1')

    expect(openHighlightsSidebar).toHaveBeenCalledOnce()
    expect(bridge.editingId.value).toBe('h1')
    expect(bridge.annotationDraft.value).toBe('已有批注')
  })

  it('edits an existing annotation with draft prefilled and cancel clears state', () => {
    const { bridge } = setup()
    const existing = {
      id: 'a1',
      highlightId: 'h1',
      bookId: 'book-1',
      content: '已有批注',
      createdAt: '2026-01-01T00:00:00Z',
      updatedAt: '2026-01-01T00:00:00Z',
    }
    const item: Highlight = { ...highlight('h1'), annotations: [existing] }

    bridge.edit(item)
    expect(bridge.editingId.value).toBe('h1')
    expect(bridge.annotationDraft.value).toBe('已有批注')

    bridge.cancelEdit()
    expect(bridge.editingId.value).toBeNull()
    expect(bridge.annotationDraft.value).toBe('')
  })

  it('selects a highlight by locator only without entering edit mode', async () => {
    const { bridge, applyLocator, openHighlightsSidebar } = setup()
    const item = highlight('h1')
    bridge.highlights.value = [item]
    bridge.editingId.value = null
    bridge.annotationDraft.value = ''

    await bridge.select(item)

    expect(applyLocator).toHaveBeenCalledWith({ type: 'epub', cfi: 'epubcfi(h1)' })
    expect(openHighlightsSidebar).toHaveBeenCalled()
    expect(bridge.editingId.value).toBeNull()
    expect(bridge.annotationDraft.value).toBe('')
  })

  it('keeps the highlight when deletion is cancelled', async () => {
    const confirmDelete = vi.fn(() => false)
    const { bridge } = setup('epub', null, confirmDelete)
    bridge.highlights.value = [highlight('h1')]

    await bridge.remove(highlight('h1'))

    expect(confirmDelete).toHaveBeenCalledWith('删除这条标注？')
    expect(remove).not.toHaveBeenCalled()
    expect(bridge.highlights.value).toHaveLength(1)
  })

  it('changes color and removes the highlight from state', async () => {
    const { bridge, removeEpubHighlight, addEpubHighlight } = setup()
    bridge.highlights.value = [highlight('h1')]

    await bridge.changeColor(highlight('h1'), 'blue')
    expect(bridge.highlights.value[0]?.color).toBe('blue')
    expect(removeEpubHighlight).toHaveBeenCalledWith('epubcfi(h1)')
    expect(addEpubHighlight).toHaveBeenCalledWith('epubcfi(h1)', 'fill-blue', expect.any(Function))

    await bridge.remove(highlight('h1'))
    expect(remove).toHaveBeenCalledWith('book-1', 'h1')
    expect(bridge.highlights.value).toEqual([])
  })

  it('creates and removes annotations while keeping the draft in sync', async () => {
    const { bridge } = setup()
    bridge.highlights.value = [highlight('h1')]
    bridge.editingId.value = 'h1'
    bridge.annotationDraft.value = '批注'

    await bridge.saveAnnotation(highlight('h1'))
    expect(createAnnotation).toHaveBeenCalledWith('book-1', 'h1', '批注')
    expect(bridge.highlights.value[0]?.annotations.map((item) => item.id)).toEqual(['a1'])
    // 保存成功后应退出编辑态并清空草稿，内联批注框不再常驻展开。
    expect(bridge.editingId.value).toBeNull()
    expect(bridge.annotationDraft.value).toBe('')

    await bridge.removeAnnotation(highlight('h1'), bridge.highlights.value[0]!.annotations[0]!)
    expect(deleteAnnotation).toHaveBeenCalledWith('book-1', 'a1')
    expect(bridge.highlights.value[0]?.annotations).toEqual([])
  })

  it('updates the first annotation and clears editing state on success', async () => {
    const { bridge } = setup()
    const existing = {
      id: 'a1',
      highlightId: 'h1',
      bookId: 'book-1',
      content: '旧批注',
      createdAt: '2026-01-01T00:00:00Z',
      updatedAt: '2026-01-01T00:00:00Z',
    }
    const withAnnotation: Highlight = { ...highlight('h1'), annotations: [existing] }
    bridge.highlights.value = [withAnnotation]
    bridge.editingId.value = 'h1'
    bridge.annotationDraft.value = '新批注'
    updateAnnotation.mockResolvedValue({ ...existing, content: '新批注' })

    await bridge.saveAnnotation(withAnnotation)

    expect(updateAnnotation).toHaveBeenCalledWith('book-1', 'a1', '新批注')
    expect(bridge.highlights.value[0]?.annotations[0]?.content).toBe('新批注')
    expect(bridge.editingId.value).toBeNull()
    expect(bridge.annotationDraft.value).toBe('')
  })
})
