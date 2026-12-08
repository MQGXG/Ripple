import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const { searchAll, push } = vi.hoisted(() => ({
  searchAll: vi.fn(),
  push: vi.fn(),
}))

vi.mock('@/features/search/services/search', () => ({ searchAll }))
vi.mock('vue-router', () => ({ useRouter: () => ({ push }) }))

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
    expect(wrapper.text()).toContain('展开其余 2 条')

    const expand = wrapper
      .findAll('button')
      .find((button) => button.text().includes('展开其余 2 条'))
    await expand!.trigger('click')

    expect(wrapper.text()).toContain('章节 6')
    expect(wrapper.text()).toContain('章节 7')
    expect(wrapper.text()).toContain('收起')

    const collapse = wrapper
      .findAll('button')
      .find((button) => button.text().trim() === '收起')
    await collapse!.trigger('click')

    expect(wrapper.text()).not.toContain('章节 6')
    expect(wrapper.text()).toContain('展开其余 2 条')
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
      .find((button) => button.text().includes('展开其余 2 条'))
    await expand!.trigger('click')
    expect(wrapper.text()).toContain('章节 7')

    await wrapper.get('input[type="search"]').setValue('龙')
    await vi.advanceTimersByTimeAsync(300)
    await flushPromises()

    expect(wrapper.text()).not.toContain('章节 7')
    expect(wrapper.text()).toContain('展开其余 2 条')
  })
})
