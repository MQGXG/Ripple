import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import ReaderSidebar from '@/features/reader/components/ReaderSidebar.vue'
import type { Excerpt, Highlight, ReaderNote } from '@/types/app'

const stubs = { RouterLink: { template: '<a><slot /></a>' } }

function makeExcerpt(index: number, content = '短摘录'): Excerpt {
  return {
    id: `e${index}`,
    bookId: 'book-1',
    documentId: null,
    chapterId: null,
    locatorJson: '',
    content,
    note: null,
    bookTitle: '观澜',
    bookFormat: 'txt',
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    tags: [],
    citedBy: [],
  }
}

function makeHighlight(index: number, text = '标注原文'): Highlight {
  return {
    id: `h${index}`,
    bookId: 'book-1',
    locatorJson: '',
    selectedText: text,
    color: 'yellow',
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    annotations: [],
  }
}

function makeNote(index: number, content = '短笔记'): ReaderNote {
  return {
    id: `n${index}`,
    bookId: 'book-1',
    locatorJson: '',
    quote: '原文片段',
    content,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
  }
}

function baseProps(overrides: Record<string, unknown> = {}) {
  return {
    tab: 'excerpts' as const,
    tocItems: [],
    activeTocId: null,
    bookmarks: [],
    highlightGroups: [],
    excerptItems: [],
    readerNotes: [],
    readerNoteGroups: [],
    readerNoteBusy: false,
    readerNoteError: null,
    editingReaderNoteId: null,
    readerNoteDraft: '',
    termGroups: [],
    contentColorEnabled: false,
    termBusy: false,
    termError: null,
    highlightColors: [{ name: 'yellow', hex: '#f5d76e' }],
    bookmarkBusy: false,
    canBookmark: true,
    highlightBusy: false,
    excerptBusy: false,
    bookmarkError: null,
    highlightError: null,
    excerptError: null,
    editingHighlightId: null,
    annotationDraft: '',
    editingExcerptId: null,
    excerptNoteDraft: '',
    ...overrides,
  }
}

function findButton(wrapper: ReturnType<typeof mount>, label: string) {
  return wrapper.findAll('button').find((button) => button.text() === label)
}

describe('ReaderSidebar long content', () => {
  it('caps every card at three lines and keeps cards the same height', () => {
    const long = '澜'.repeat(5000)
    const wrapper = mount(ReaderSidebar, {
      props: baseProps({
        excerptItems: [
          { excerpt: makeExcerpt(1, long), label: '第一章' },
          { excerpt: makeExcerpt(2, '短摘录'), label: '第二章' },
        ],
      }),
      global: { stubs },
    })

    const bodies = wrapper.findAll('p.line-clamp-3')

    expect(bodies).toHaveLength(2)
    for (const body of bodies) {
      expect(body.classes()).toContain('line-clamp-3')
      expect(body.classes()).toContain('min-h-[72px]')
      expect(body.classes()).toContain('break-words')
    }
    expect(wrapper.find('[data-sidebar-detail]').exists()).toBe(false)
  })

  it('renders only the first batch and appends on demand', async () => {
    const excerptItems = Array.from({ length: 40 }, (_, index) => ({
      excerpt: makeExcerpt(index),
      label: '第一章',
    }))
    const wrapper = mount(ReaderSidebar, {
      props: baseProps({ excerptItems }),
      global: { stubs },
    })

    expect(wrapper.findAll('ul > li')).toHaveLength(30)
    const more = wrapper.find('[data-sidebar-more] button')
    expect(more.text()).toContain('继续显示（已显示 30 / 40）')

    await more.trigger('click')
    expect(wrapper.findAll('ul > li')).toHaveLength(40)
    expect(wrapper.find('[data-sidebar-more]').exists()).toBe(false)
  })

  it('opens a stable detail view with full text, editing and save', async () => {
    const content = '澜'.repeat(3000)
    const excerpt = makeExcerpt(1, content)
    const wrapper = mount(ReaderSidebar, {
      props: baseProps({
        excerptItems: [{ excerpt, label: '第一章' }],
      }),
      global: { stubs },
    })

    await wrapper.get('[aria-label="查看全文"]').trigger('click')

    const detail = wrapper.find('[data-sidebar-detail]')
    expect(detail.exists()).toBe(true)
    expect(detail.text()).toContain('3000 字')
    expect(detail.find('p.whitespace-pre-wrap').text()).toBe(content)
    expect(findButton(wrapper, '编辑')!.exists()).toBe(true)

    await findButton(wrapper, '编辑')!.trigger('click')
    expect(wrapper.emitted('update:excerptNoteDraft')).toEqual([['']])
    expect(detail.find('textarea').exists()).toBe(true)

    await detail.find('textarea').setValue('新备注')
    expect(wrapper.emitted('update:excerptNoteDraft')?.at(-1)).toEqual(['新备注'])

    await findButton(wrapper, '保存')!.trigger('click')
    expect(wrapper.emitted('saveExcerptNote')?.at(-1)).toEqual([excerpt])

    await findButton(wrapper, '返回列表')!.trigger('click')
    expect(wrapper.find('[data-sidebar-detail]').exists()).toBe(false)
  })

  it('emits the original action from the detail view', async () => {
    const excerpt = makeExcerpt(1, '摘录正文')
    const wrapper = mount(ReaderSidebar, {
      props: baseProps({ excerptItems: [{ excerpt, label: '第一章' }] }),
      global: { stubs },
    })

    await wrapper.get('[aria-label="查看全文"]').trigger('click')
    await findButton(wrapper, '返回原文')!.trigger('click')

    expect(wrapper.emitted('selectExcerpt')).toEqual([[excerpt]])
  })

  it('filters the current tab before batching and clears the detail on tab change', async () => {
    const note = makeNote(1, '关于观澜的笔记')
    const other = makeNote(2, '无关内容')
    const highlight = makeHighlight(1, '澜青')
    const wrapper = mount(ReaderSidebar, {
      props: baseProps({
        tab: 'notes',
        readerNotes: [note, other],
        readerNoteGroups: [{ key: 'c1', label: '第一章', notes: [note, other] }],
        highlightGroups: [{ key: 'c1', label: '第一章', items: [highlight] }],
      }),
      global: { stubs },
    })

    const query = wrapper.find('input[aria-label="筛选当前页签"]')
    expect(query.exists()).toBe(true)
    await query.setValue('观澜')
    expect(wrapper.findAll('ul > li')).toHaveLength(1)
    expect(wrapper.text()).toContain('筛出 1')

    await query.setValue('')
    await wrapper.get('[aria-label="查看全文"]').trigger('click')
    expect(wrapper.find('[data-sidebar-detail]').exists()).toBe(true)

    await wrapper.setProps({ tab: 'highlights' })
    expect(wrapper.find('[data-sidebar-detail]').exists()).toBe(false)
    expect(wrapper.text()).toContain('澜青')
  })

  it('shows an empty state when the filter matches nothing', async () => {
    const wrapper = mount(ReaderSidebar, {
      props: baseProps({ excerptItems: [{ excerpt: makeExcerpt(1), label: '第一章' }] }),
      global: { stubs },
    })

    await wrapper.find('input[aria-label="筛选当前页签"]').setValue('不存在')

    expect(wrapper.text()).toContain('没有匹配的摘录，换个词试试。')
    expect(wrapper.findAll('ul > li')).toHaveLength(0)
  })
})
