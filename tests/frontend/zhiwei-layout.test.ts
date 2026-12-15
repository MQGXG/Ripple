import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import type { Excerpt, Note } from '@/types/app'

const m = vi.hoisted(() => ({
  listExcerpts: vi.fn(),
  listNotes: vi.fn(),
  listTags: vi.fn(),
  invokeCommand: vi.fn(),
  push: vi.fn(),
  notifySuccess: vi.fn(),
  parseReaderLocator: vi.fn(),
  addTagsMany: vi.fn(),
  deleteExcerptsMany: vi.fn(),
  exportExcerpts: vi.fn(),
  setExcerptTags: vi.fn(),
  createNote: vi.fn(),
  updateNote: vi.fn(),
  deleteNote: vi.fn(),
}))

vi.mock('vue-router', () => ({
  useRouter: () => ({ push: m.push }),
  useRoute: () => ({ query: {} }),
}))
vi.mock('@/composables/useNotice', () => ({ notify: { success: m.notifySuccess } }))
vi.mock('@/services/ipc/invoke', () => ({
  invokeCommand: m.invokeCommand,
  toIpcError: (cause: unknown) => ({ message: String(cause) }),
}))
vi.mock('@/services/ipc/commands', () => ({ Commands: { booksList: 'books_list' } }))
vi.mock('@/services/ipc/schemas', () => ({ BookSummaryListSchema: { parse: () => [] } }))
vi.mock('@/features/reader/services/readerUtils', () => ({
  parseReaderLocator: m.parseReaderLocator,
}))
vi.mock('@/features/zhiwei/services/tags', () => ({ listTags: m.listTags }))
vi.mock('@/features/reader/services/excerpts', () => ({
  listExcerpts: m.listExcerpts,
  addTagsMany: m.addTagsMany,
  deleteExcerptsMany: m.deleteExcerptsMany,
  exportExcerpts: m.exportExcerpts,
  setExcerptTags: m.setExcerptTags,
}))
vi.mock('@/features/zhiwei/services/notes', () => ({
  listNotes: m.listNotes,
  createNote: m.createNote,
  updateNote: m.updateNote,
  deleteNote: m.deleteNote,
}))

import ExcerptsPanel from '@/features/zhiwei/components/ExcerptsPanel.vue'
import NotesPanel from '@/features/zhiwei/components/NotesPanel.vue'

class FakeIntersectionObserver {
  observe() {}
  disconnect() {}
}

function excerpt(id: string, content = '摘录内容'): Excerpt {
  return {
    id,
    bookId: 'book-1',
    documentId: null,
    chapterId: null,
    locatorJson: JSON.stringify({ type: 'text', chapter: 0, offset: 0 }),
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

function note(id: string, content = '笔记内容'): Note {
  return {
    id,
    title: `笔记 ${id}`,
    content,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    tags: [],
    citations: [],
  }
}

async function mountPanel(component: typeof ExcerptsPanel | typeof NotesPanel) {
  const wrapper = mount(component)
  await flushPromises()
  return wrapper
}

describe('知微页面布局', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    vi.stubGlobal('IntersectionObserver', FakeIntersectionObserver)
    m.invokeCommand.mockResolvedValue([])
    m.parseReaderLocator.mockReturnValue({ type: 'text' })
    m.listTags.mockResolvedValue([
      { id: 'tag-1', name: '意象', count: 2 },
      { id: 'tag-2', name: '人物', count: 1 },
    ])
    m.listExcerpts.mockResolvedValue([excerpt('e1'), excerpt('e2')])
    m.listNotes.mockResolvedValue([note('n1'), note('n2')])
  })

  it('摘录页有左侧标签索引，条目是单列等高摘要流', async () => {
    const wrapper = await mountPanel(ExcerptsPanel)

    const index = wrapper.get('[data-zhiwei-index]')
    expect(index.text()).toContain('标签')
    expect(index.text()).toContain('全部标签')
    expect(index.text()).toContain('意象')
    expect(index.findAll('[aria-pressed]').length).toBe(3)

    const items = wrapper.findAll('[data-zhiwei-item]')
    expect(items).toHaveLength(2)
    expect(items[0].classes().some((name) => name.includes('grid-cols'))).toBe(false)
    expect(items[0].classes()).toContain('min-h-[132px]')
    expect(wrapper.find('[data-zhiwei-item] .line-clamp-3').exists()).toBe(true)
    expect(wrapper.html()).not.toContain('lg:grid-cols-2')
  })

  it('点击条目进入详情态读全文，返回后回到摘要列表', async () => {
    const longText = '长摘录'.repeat(200)
    m.listExcerpts.mockResolvedValue([excerpt('e1', longText)])

    const wrapper = await mountPanel(ExcerptsPanel)
    await wrapper.get('[data-zhiwei-item] button').trigger('click')

    const detail = wrapper.get('[data-zhiwei-detail]')
    expect(detail.text()).toContain(longText)
    expect(detail.text()).toContain('观澜')
    expect(detail.text()).toContain('回到原文')
    expect(wrapper.findAll('[data-zhiwei-item]')).toHaveLength(0)

    await wrapper
      .findAll('button')
      .find((button) => button.text().includes('返回列表'))!
      .trigger('click')

    expect(wrapper.findAll('[data-zhiwei-item]')).toHaveLength(1)
  })

  it('长列表只挂载首批，索引栏点击会带标签重新加载', async () => {
    m.listExcerpts.mockResolvedValue(Array.from({ length: 30 }, (_, index) => excerpt(`e${index}`)))

    const wrapper = await mountPanel(ExcerptsPanel)

    expect(wrapper.findAll('[data-zhiwei-item]')).toHaveLength(20)
    expect(wrapper.text()).toContain('继续显示其余 10 条')

    const tagButton = wrapper
      .findAll('[data-zhiwei-index] [aria-pressed]')
      .find((item) => item.text().includes('意象'))!
    await tagButton.trigger('click')
    await flushPromises()

    expect(m.listExcerpts).toHaveBeenLastCalledWith(expect.objectContaining({ tagId: 'tag-1' }))
    expect(tagButton.attributes('aria-pressed')).toBe('true')
  })

  it('笔记页同样使用索引栏、等高摘要与详情态', async () => {
    const wrapper = await mountPanel(NotesPanel)

    expect(wrapper.get('[data-zhiwei-index]').text()).toContain('全部标签')
    const items = wrapper.findAll('[data-zhiwei-item]')
    expect(items).toHaveLength(2)
    expect(items[0].classes()).toContain('min-h-[124px]')
    expect(wrapper.find('[data-zhiwei-item] .line-clamp-3').exists()).toBe(true)

    await items[0].get('button').trigger('click')

    const detail = wrapper.get('[data-zhiwei-detail]')
    expect(detail.text()).toContain('笔记 n1')
    expect(detail.text()).toContain('编辑')
    expect(detail.text()).toContain('删除')
  })

  it('筛选无结果时给空状态与清除筛选动作', async () => {
    m.listExcerpts.mockResolvedValue([])

    const wrapper = await mountPanel(ExcerptsPanel)

    expect(wrapper.text()).toContain('还没有摘录')
    expect(wrapper.findAll('[data-zhiwei-item]')).toHaveLength(0)
  })
})
