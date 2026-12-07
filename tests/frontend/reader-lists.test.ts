import { describe, expect, it } from 'vitest'
import { ref } from 'vue'
import { useReaderLists } from '@/features/reader/composables/useReaderLists'

function setup() {
  return useReaderLists({
    textChapters: ref([
      { title: '第一章', content: 'a' },
      { title: '第二章', content: 'b' },
    ]),
    toc: ref([
      { id: 'c1', label: '第一章', href: 'Text/ch1.xhtml', level: 0 },
      { id: 'c2', label: '第二章', href: 'Text/ch2.xhtml#part', level: 0 },
    ]),
    highlights: ref([
      {
        id: 'h1',
        bookId: 'book-1',
        locatorJson: JSON.stringify({ type: 'text', chapter: 0, offset: 0 }),
        selectedText: 'x',
        color: 'yellow',
        createdAt: '2026-01-01T00:00:00Z',
        updatedAt: '2026-01-01T00:00:00Z',
        annotations: [],
      },
      {
        id: 'h2',
        bookId: 'book-1',
        locatorJson: JSON.stringify({ type: 'pdf', page: 3 }),
        selectedText: 'y',
        color: 'blue',
        createdAt: '2026-01-01T00:00:00Z',
        updatedAt: '2026-01-01T00:00:00Z',
        annotations: [],
      },
    ]),
    excerpts: ref([
      {
        id: 'e1',
        bookId: 'book-1',
        documentId: null,
        chapterId: null,
        locatorJson: JSON.stringify({ type: 'text', chapter: 1, offset: 0 }),
        content: '摘录',
        note: null,
        bookTitle: '观澜',
        bookFormat: 'txt',
        createdAt: '2026-01-01T00:00:00Z',
        updatedAt: '2026-01-01T00:00:00Z',
        tags: [],
        citedBy: [],
      },
    ]),
    readerNotes: ref([
      {
        id: 'n1',
        bookId: 'book-1',
        locatorJson: JSON.stringify({ type: 'text', chapter: 0, offset: 1 }),
        quote: '原文',
        content: '笔记',
        createdAt: '2026-01-01T00:00:00Z',
        updatedAt: '2026-01-01T00:00:00Z',
      },
    ]),
  })
}

describe('useReaderLists', () => {
  it('labels locators across formats', () => {
    const lists = setup()

    expect(lists.locatorLabel(null)).toBe('未知位置')
    expect(lists.locatorLabel({ type: 'text', chapter: 0, offset: 0 })).toBe('第一章')
    expect(lists.locatorLabel({ type: 'pdf', page: 3 })).toBe('第 3 页')
    expect(lists.locatorLabel({ type: 'epub', cfi: 'x', href: 'Text/ch2.xhtml#part' })).toBe(
      '第二章',
    )
  })

  it('groups highlights by text chapter and pdf page', () => {
    const lists = setup()

    expect(lists.highlightGroups.value.map((group) => group.label)).toEqual([
      '第一章',
      '第 3 页',
    ])
  })

  it('labels excerpts', () => {
    const lists = setup()

    expect(lists.excerptItems.value).toEqual([
      expect.objectContaining({ label: '第二章' }),
    ])
  })

  it('groups reader notes by locator label', () => {
    const lists = setup()

    expect(lists.readerNoteGroups.value).toEqual([
      expect.objectContaining({ label: '第一章', notes: [expect.objectContaining({ id: 'n1' })] }),
    ])
  })
})
