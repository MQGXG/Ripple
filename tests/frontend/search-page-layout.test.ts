import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const { searchAll, push } = vi.hoisted(() => ({
  searchAll: vi.fn(),
  push: vi.fn(),
}))

vi.mock('@/features/search/services/search', () => ({ searchAll }))
vi.mock('vue-router', () => ({ useRouter: () => ({ push }) }))

import SearchResultIcon from '@/features/search/components/SearchResultIcon.vue'
import SearchPage from '@/features/search/pages/SearchPage.vue'

function documentResult(index: number) {
  return {
    kind: 'document' as const,
    id: `doc-${index}`,
    title: `章节 ${index}`,
    snippet: `第 ${index} 章摘录`,
    matchCount: 1,
    bookId: null,
    workId: 'work-1',
    documentId: `doc-${index}`,
  }
}

describe('SearchPage 结果分组', () => {
  beforeEach(() => {
    vi.useFakeTimers()
    searchAll.mockReset()
    push.mockReset()
  })

  afterEach(() => {
    vi.useRealTimers()
  })

  it('长列表默认只显示 6 条，可展开与收起', async () => {
    searchAll.mockResolvedValue([
      ...Array.from({ length: 8 }, (_, index) => documentResult(index)),
      {
        kind: 'book',
        id: 'book-1',
        title: '书籍一',
        snippet: '',
        matchCount: 1,
        bookId: 'book-1',
        workId: null,
        documentId: null,
      },
    ])

    const wrapper = mount(SearchPage)
    await wrapper.get('input[type="search"]').setValue('路')
    await vi.advanceTimersByTimeAsync(300)
    await flushPromises()

    expect(wrapper.text()).toContain('章节 0')
    expect(wrapper.text()).toContain('章节 5')
    expect(wrapper.text()).not.toContain('章节 6')
    expect(wrapper.text()).toContain('书籍一')
    expect(wrapper.text()).toContain('共 9 条结果')
    expect(wrapper.text()).toContain('显示全部 8 条')

    const expand = wrapper
      .findAll('button')
      .find((button) => button.text().includes('显示全部 8 条'))
    await expand!.trigger('click')

    expect(wrapper.text()).toContain('章节 6')
    expect(wrapper.text()).toContain('章节 7')
    expect(wrapper.text()).toContain('收起')

    const collapse = wrapper
      .findAll('button')
      .find((button) => button.text().trim() === '收起')
    await collapse!.trigger('click')

    expect(wrapper.text()).not.toContain('章节 6')
    expect(wrapper.text()).toContain('显示全部 8 条')
  })

  it('命中片段高亮，并显示命中数与分类图标', async () => {
    searchAll.mockResolvedValue([
      { ...documentResult(0), snippet: '夜色里路过旧桥，又路过了巷口', matchCount: 3 },
    ])

    const wrapper = mount(SearchPage)
    await wrapper.get('input[type="search"]').setValue('路')
    await vi.advanceTimersByTimeAsync(300)
    await flushPromises()

    expect(wrapper.findAll('mark').map((mark) => mark.text())).toEqual(['路', '路'])
    expect(wrapper.text()).toContain('3 处')
    expect(wrapper.findAllComponents(SearchResultIcon).length).toBeGreaterThan(0)
  })

  it('没有结果时用品牌文案', async () => {
    searchAll.mockResolvedValue([])

    const wrapper = mount(SearchPage)
    await wrapper.get('input[type="search"]').setValue('未见')
    await vi.advanceTimersByTimeAsync(300)
    await flushPromises()

    expect(wrapper.text()).toContain('未见其澜。换个词试试。')
  })

  it('更换关键词后重置展开状态', async () => {
    searchAll.mockResolvedValue(
      Array.from({ length: 8 }, (_, index) => documentResult(index)),
    )

    const wrapper = mount(SearchPage)
    await wrapper.get('input[type="search"]').setValue('路')
    await vi.advanceTimersByTimeAsync(300)
    await flushPromises()

    const expand = wrapper
      .findAll('button')
      .find((button) => button.text().includes('显示全部 8 条'))
    await expand!.trigger('click')
    expect(wrapper.text()).toContain('章节 7')

    await wrapper.get('input[type="search"]').setValue('龙')
    await vi.advanceTimersByTimeAsync(300)
    await flushPromises()

    expect(wrapper.text()).not.toContain('章节 7')
    expect(wrapper.text()).toContain('显示全部 8 条')
  })
})
