import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import type { ReaderNote } from '@/types/app'

const { list, create, update, remove } = vi.hoisted(() => ({
  list: vi.fn(),
  create: vi.fn(),
  update: vi.fn(),
  remove: vi.fn(),
}))

vi.mock('@/features/reader/services/readerNotes', () => ({
  listReaderNotes: list,
  createReaderNote: create,
  updateReaderNote: update,
  deleteReaderNote: remove,
}))

import { useReaderNotes } from '@/features/reader/composables/useReaderNotes'

function note(id: string, content = id): ReaderNote {
  return {
    id,
    bookId: 'book-1',
    locatorJson: JSON.stringify({ type: 'text', chapter: 0, offset: 0 }),
    quote: '原文',
    content,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
  }
}

function setup(confirmDelete?: (message: string) => boolean) {
  const applyLocator = vi.fn(async () => {})
  const openNotesSidebar = vi.fn()

  return {
    applyLocator,
    openNotesSidebar,
    bridge: useReaderNotes({
      bookId: ref('book-1'),
      applyLocator,
      openNotesSidebar,
      confirmDelete,
    }),
  }
}

describe('useReaderNotes', () => {
  beforeEach(() => {
    list.mockReset().mockResolvedValue([note('n1')])
    create.mockReset().mockResolvedValue(note('n2'))
    update.mockReset().mockImplementation(async (id: string, content: string) => note(id, content))
    remove.mockReset().mockResolvedValue(undefined)
  })

  it('loads notes and falls back to empty on failure', async () => {
    const { bridge } = setup()

    await bridge.load()
    expect(bridge.notes.value.map((item) => item.id)).toEqual(['n1'])

    list.mockRejectedValueOnce(new Error('boom'))
    await bridge.load()
    expect(bridge.notes.value).toEqual([])
  })

  it('creates a note from the composer and opens the notes sidebar', async () => {
    const { bridge, openNotesSidebar } = setup()
    bridge.composer.locatorJson = JSON.stringify({ type: 'text', chapter: 1, offset: 2 })
    bridge.composer.quote = '原文'
    bridge.composer.open = true

    await bridge.saveComposer('心得')

    expect(create).toHaveBeenCalledWith({
      bookId: 'book-1',
      locatorJson: JSON.stringify({ type: 'text', chapter: 1, offset: 2 }),
      quote: '原文',
      content: '心得',
    })
    expect(bridge.notes.value.map((item) => item.id)).toContain('n2')
    expect(bridge.lastCreatedId.value).toBe('n2')
    expect(bridge.composer.open).toBe(false)
    expect(openNotesSidebar).toHaveBeenCalledOnce()
  })

  it('updates an existing note when the composer has an editing id', async () => {
    const { bridge, openNotesSidebar } = setup()
    bridge.notes.value = [note('n1', '旧内容')]
    bridge.composer.editingId = 'n1'

    await bridge.saveComposer('新内容')

    expect(update).toHaveBeenCalledWith('n1', '新内容')
    expect(bridge.notes.value[0]?.content).toBe('新内容')
    expect(openNotesSidebar).not.toHaveBeenCalled()
  })

  it('edits and saves inline', async () => {
    const { bridge } = setup()
    bridge.notes.value = [note('n1', '旧内容')]

    bridge.edit(note('n1', '旧内容'))
    expect(bridge.editingId.value).toBe('n1')
    expect(bridge.draft.value).toBe('旧内容')

    bridge.draft.value = '新内容'
    await bridge.save(note('n1', '旧内容'))

    expect(bridge.notes.value[0]?.content).toBe('新内容')
    expect(bridge.editingId.value).toBeNull()
    expect(bridge.draft.value).toBe('')
  })

  it('cancels inline editing without changing the note', () => {
    const { bridge } = setup()
    bridge.notes.value = [note('n1', '旧内容')]

    bridge.edit(note('n1', '旧内容'))
    bridge.draft.value = '未保存草稿'
    bridge.cancelEdit()

    expect(bridge.editingId.value).toBeNull()
    expect(bridge.draft.value).toBe('')
    expect(bridge.notes.value[0]?.content).toBe('旧内容')
  })

  it('removes a note after confirmation', async () => {
    const confirmDelete = vi.fn(() => true)
    const { bridge } = setup(confirmDelete)
    bridge.notes.value = [note('n1'), note('n2')]
    bridge.editingId.value = 'n1'
    bridge.draft.value = '草稿'

    await bridge.remove(note('n1'))

    expect(confirmDelete).toHaveBeenCalledWith('删除这条阅读笔记？')
    expect(remove).toHaveBeenCalledWith('n1')
    expect(bridge.notes.value.map((item) => item.id)).toEqual(['n2'])
    expect(bridge.editingId.value).toBeNull()
    expect(bridge.draft.value).toBe('')
  })

  it('keeps the note when deletion is cancelled', async () => {
    const { bridge } = setup(() => false)
    bridge.notes.value = [note('n1')]

    await bridge.remove(note('n1'))

    expect(remove).not.toHaveBeenCalled()
    expect(bridge.notes.value).toHaveLength(1)
  })

  it('selects a note by applying its locator', async () => {
    const { bridge, applyLocator } = setup()

    await bridge.select(note('n1'))

    expect(applyLocator).toHaveBeenCalledWith({ type: 'text', chapter: 0, offset: 0 })
  })
})
