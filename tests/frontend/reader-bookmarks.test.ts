import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import type { Bookmark } from '@/types/app'

const { list, create, remove } = vi.hoisted(() => ({
  list: vi.fn(),
  create: vi.fn(),
  remove: vi.fn(),
}))

vi.mock('@/features/reader/services/bookmarks', () => ({
  listBookmarks: list,
  createBookmark: create,
  deleteBookmark: remove,
}))

import { useReaderBookmarks } from '@/features/reader/composables/useReaderBookmarks'

function bookmark(id: string): Bookmark {
  return {
    id,
    bookId: 'book-1',
    locatorJson: JSON.stringify({ type: 'text', chapter: 0, offset: 0 }),
    label: id,
    createdAt: '2026-01-01T00:00:00Z',
  }
}

function setup(locator: { type: 'text'; chapter: number; offset: number } | null = null) {
  const applyLocator = vi.fn(async () => {})

  return {
    applyLocator,
    bridge: useReaderBookmarks({
      bookId: ref('book-1'),
      mode: ref<'epub' | 'text' | 'pdf' | null>('text'),
      textChapters: ref([
        { title: '序章', content: 'a' },
        { title: '第一章', content: 'b' },
      ]),
      textChapterIndex: ref(1),
      pdfPage: ref(1),
      pdfPageCount: ref(0),
      currentHref: () => null,
      toc: ref([]),
      currentLocator: () => locator,
      applyLocator,
    }),
  }
}

describe('useReaderBookmarks', () => {
  beforeEach(() => {
    list.mockReset().mockResolvedValue([bookmark('b1')])
    create.mockReset().mockResolvedValue(bookmark('b2'))
    remove.mockReset().mockResolvedValue(undefined)
  })

  it('loads bookmarks and falls back to empty on failure', async () => {
    const { bridge } = setup()

    await bridge.load()
    expect(bridge.bookmarks.value).toHaveLength(1)

    list.mockRejectedValueOnce(new Error('boom'))
    await bridge.load()
    expect(bridge.bookmarks.value).toEqual([])
  })

  it('adds a bookmark with the current locator and label', async () => {
    const { bridge } = setup({ type: 'text', chapter: 1, offset: 20 })

    await bridge.add()

    expect(create).toHaveBeenCalledWith(
      'book-1',
      JSON.stringify({ type: 'text', chapter: 1, offset: 20 }),
      '第一章',
    )
    expect(bridge.bookmarks.value.map((item) => item.id)).toEqual(['b2'])
    expect(bridge.busy.value).toBe(false)
  })

  it('does nothing without a current locator', async () => {
    const { bridge } = setup(null)

    await bridge.add()

    expect(create).not.toHaveBeenCalled()
  })

  it('surfaces add failures without throwing', async () => {
    const { bridge } = setup({ type: 'text', chapter: 0, offset: 0 })
    create.mockRejectedValueOnce({ code: 'BOOKMARK_FAILED', message: '保存失败' })

    await bridge.add()

    expect(bridge.error.value).toBe('保存失败')
    expect(bridge.busy.value).toBe(false)
  })

  it('removes a bookmark from the list', async () => {
    const { bridge } = setup()
    bridge.bookmarks.value = [bookmark('b1'), bookmark('b2')]

    await bridge.remove(bookmark('b1'))

    expect(remove).toHaveBeenCalledWith('book-1', 'b1')
    expect(bridge.bookmarks.value.map((item) => item.id)).toEqual(['b2'])
  })

  it('opens a bookmark locator', async () => {
    const { bridge, applyLocator } = setup()

    await bridge.open(bookmark('b1'))

    expect(applyLocator).toHaveBeenCalledWith({ type: 'text', chapter: 0, offset: 0 })
  })
})
