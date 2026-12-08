import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const { searchAll } = vi.hoisted(() => ({ searchAll: vi.fn() }))

vi.mock('@/features/search/services/search', () => ({ searchAll }))

import WorkSearchPanel from '@/features/writer/components/WorkSearchPanel.vue'

function mountPanel(overrides: Record<string, unknown> = {}) {
  return mount(WorkSearchPanel, {
    props: {
      open: true,
      workId: 'work-1',
      activeDocumentId: null,
      ...overrides,
    },
  })
}

describe('WorkSearchPanel', () => {
  beforeEach(() => {
    searchAll.mockReset()
    searchAll.mockResolvedValue([
      {
        kind: 'document',
        id: 'doc-1',
        title: '第一章',
        snippet: '……江湖夜雨……',
        matchCount: 2,
        bookId: null,
        workId: 'work-1',
        documentId: 'doc-1',
      },
    ])
  })

  afterEach(() => {
    vi.useRealTimers()
  })

  it('输入后防抖搜索当前作品', async () => {
    vi.useFakeTimers()
    const wrapper = mountPanel()

    await wrapper.get('input').setValue('江湖')
    await vi.advanceTimersByTimeAsync(300)
    await flushPromises()

    expect(searchAll).toHaveBeenCalledWith('江湖', 200, 'work-1')
    expect(wrapper.text()).toContain('第一章')
    expect(wrapper.text()).toContain('江湖夜雨')
    expect(wrapper.text()).toContain('2 处')
    expect(wrapper.get('mark').text()).toBe('江湖')
  })

  it('点击结果派发 openDocument', async () => {
    vi.useFakeTimers()
    const wrapper = mountPanel()

    await wrapper.get('input').setValue('江湖')
    await vi.advanceTimersByTimeAsync(300)
    await flushPromises()

    const result = wrapper.findAll('button').find((item) => item.text().includes('第一章'))
    await result!.trigger('click')

    expect(wrapper.emitted('openDocument')?.[0]).toEqual(['doc-1', '江湖'])
  })

  it('空查询显示提示且不搜索', async () => {
    vi.useFakeTimers()
    const wrapper = mountPanel()

    await wrapper.get('input').setValue('   ')
    await vi.advanceTimersByTimeAsync(300)
    await flushPromises()

    expect(searchAll).not.toHaveBeenCalled()
    expect(wrapper.text()).toContain('输入关键词开始搜索')
  })

  it('无结果时显示空状态', async () => {
    searchAll.mockResolvedValue([])
    vi.useFakeTimers()
    const wrapper = mountPanel()

    await wrapper.get('input').setValue('不存在')
    await vi.advanceTimersByTimeAsync(300)
    await flushPromises()

    expect(wrapper.text()).toContain('没有找到匹配内容')
  })
})
