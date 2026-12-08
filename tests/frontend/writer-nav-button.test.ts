import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'

import WriterNavButton from '@/features/writer/components/WriterNavButton.vue'

describe('WriterNavButton', () => {
  it('renders an icon above the label and uses the title for tooltip and screen readers', () => {
    const wrapper = mount(WriterNavButton, {
      props: { icon: 'search', label: '搜索', title: '全文搜索' },
    })

    expect(wrapper.text()).toContain('搜索')
    expect(wrapper.find('svg').exists()).toBe(true)
    expect(wrapper.attributes('title')).toBe('全文搜索')
    expect(wrapper.attributes('aria-label')).toBe('全文搜索')
    expect(wrapper.attributes('aria-pressed')).toBeUndefined()
  })

  it('falls back to the label when no title is provided', () => {
    const wrapper = mount(WriterNavButton, {
      props: { icon: 'toc', label: '目录' },
    })

    expect(wrapper.attributes('title')).toBe('目录')
    expect(wrapper.attributes('aria-label')).toBe('目录')
  })

  it('marks the active state for toggle buttons', () => {
    const wrapper = mount(WriterNavButton, {
      props: { icon: 'find', label: '查找', active: true },
    })

    expect(wrapper.attributes('aria-pressed')).toBe('true')
    expect(wrapper.classes()).toContain('bg-surface-muted')
    expect(wrapper.classes()).toContain('text-ink')
  })

  it('uses the danger variant without toggle semantics', () => {
    const wrapper = mount(WriterNavButton, {
      props: { icon: 'trash', label: '删除', danger: true },
    })

    expect(wrapper.classes()).toContain('text-danger/75')
    expect(wrapper.attributes('aria-pressed')).toBeUndefined()
  })

  it('emits click when pressed', async () => {
    const wrapper = mount(WriterNavButton, {
      props: { icon: 'more', label: '更多' },
    })

    await wrapper.trigger('click')

    expect(wrapper.emitted('click')).toHaveLength(1)
  })
})
