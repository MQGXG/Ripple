import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import type { Excerpt } from '@/types/app'

const { list, create, update, remove } = vi.hoisted(() => ({
  list: vi.fn(),
  create: vi.fn(),
  update: vi.fn(),
  remove: vi.fn(),
}))

vi.mock('@/features/reader/services/excerpts', () => ({
  listExcerpts: list,
  createExcerpt: create,
  updateExcerptNote: update,
  deleteExcerpt: remove,
}))

import { useReaderExcerpts } from '@/features/reader/composables/useReaderExcerpts'

function excerpt(id: string, note: string | null = null): Excerpt {
  return {
    id,
    bookId: 'book-1',
    documentId: null,
    chapterId: null,
    locatorJson: JSON.stringify({ type: 'text', chapter: 0, offset: 0 }),
    content: '摘录内容',
    note,
    bookTitle: '观澜',
    bookFormat: 'txt',
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    tags: [],
    citedBy: [],
  }
}

function setup() {
  const applyLocator = vi.fn(async () => {})
  const openExcerptsSidebar = vi.fn()
  const clearSelection = vi.fn()

  return {
    applyLocator,
    openExcerptsSidebar,
    clearSelection,
    bridge: useReaderExcerpts({
      bookId: ref('book-1'),
      applyLocator,
      openExcerptsSidebar,
      clearSelection,
    }),
  }
}

describe('useReaderExcerpts', () => {
  beforeEach(() => {
    list.mockReset().mockResolvedValue([excerpt('e1')])
    create.mockReset().mockResolvedValue(excerpt('e2'))
    update.mockReset().mockImplementation(
      async (_bookId: string, id: string, note: string | null) => excerpt(id, note),
    )
    remove.mockReset().mockResolvedValue(undefined)
  })

  it('loads excerpts and falls back to empty on failure', async () => {
    const { bridge } = setup()

    await bridge.load()
    expect(bridge.excerpts.value.map((item) => item.id)).toEqual(['e1'])

    list.mockRejectedValueOnce(new Error('boom'))
    await bridge.load()
    expect(bridge.excerpts.value).toEqual([])
  })

  it('creates an excerpt, clears the selection and opens the sidebar', async () => {
    const { bridge, clearSelection, openExcerptsSidebar } = setup()
    const locatorJson = JSON.stringify({ type: 'text', chapter: 1, offset: 5 })

    const saved = await bridge.createFromSelection('选中文本', locatorJson)

    expect(create).toHaveBeenCalledWith('book-1', locatorJson, '选中文本')
    expect(saved?.id).toBe('e2')
    expect(bridge.excerpts.value.map((item) => item.id)).toEqual(['e2'])
    expect(clearSelection).toHaveBeenCalledOnce()
    expect(openExcerptsSidebar).toHaveBeenCalledOnce()
    expect(bridge.editingId.value).toBe('e2')
    expect(bridge.noteDraft.value).toBe('')
  })

  it('selects an excerpt by locator and preloads its note', async () => {
    const { bridge, applyLocator, openExcerptsSidebar } = setup()

    await bridge.select(excerpt('e1', '旧备注'))

    expect(applyLocator).toHaveBeenCalledWith({ type: 'text', chapter: 0, offset: 0 })
    expect(openExcerptsSidebar).toHaveBeenCalledOnce()
    expect(bridge.editingId.value).toBe('e1')
    expect(bridge.noteDraft.value).toBe('旧备注')
  })

  it('removes an excerpt and clears editing state', async () => {
    const { bridge } = setup()
    bridge.excerpts.value = [excerpt('e1'), excerpt('e2')]
    bridge.editingId.value = 'e1'
    bridge.noteDraft.value = '草稿'

    await bridge.remove(excerpt('e1'))

    expect(remove).toHaveBeenCalledWith('book-1', 'e1')
    expect(bridge.excerpts.value.map((item) => item.id)).toEqual(['e2'])
    expect(bridge.editingId.value).toBeNull()
    expect(bridge.noteDraft.value).toBe('')
  })

  it('saves a trimmed note and treats blank as null', async () => {
    const { bridge } = setup()
    bridge.excerpts.value = [excerpt('e1')]
    bridge.editingId.value = 'e1'
    bridge.noteDraft.value = '   '

    await bridge.saveNote(excerpt('e1'))

    expect(update).toHaveBeenCalledWith('book-1', 'e1', null)
    expect(bridge.editingId.value).toBeNull()
    expect(bridge.noteDraft.value).toBe('')
  })

  it('surfaces create failures without throwing', async () => {
    const { bridge, clearSelection, openExcerptsSidebar } = setup()
    create.mockRejectedValueOnce({ code: 'EXCERPT_INVALID_INPUT', message: '摘录创建失败' })

    const saved = await bridge.createFromSelection('文本', '{}')

    expect(saved).toBeNull()
    expect(bridge.error.value).toBe('摘录创建失败')
    expect(clearSelection).not.toHaveBeenCalled()
    expect(openExcerptsSidebar).not.toHaveBeenCalled()
  })
})
