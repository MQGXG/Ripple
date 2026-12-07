import { describe, expect, it, vi } from 'vitest'
import { mount } from '@vue/test-utils'
import ReaderTextBody from '@/features/reader/components/ReaderTextBody.vue'

function mountBody(overrides: Record<string, unknown> = {}) {
  return mount(ReaderTextBody, {
    props: {
      chapterTitle: '第一章',
      showChapterTitle: true,
      pageWidth: 720,
      paragraphs: [
        {
          start: 10,
          segments: [
            { text: '普通', color: null },
            { text: '高亮', color: 'yellow' },
            { text: '命中', color: null, search: true },
          ],
        },
      ],
      textStyle: { fontSize: '18px' },
      paragraphSpacing: 1.2,
      firstLineIndent: 2,
      highlightFill: (color) => `fill-${color ?? 'none'}`,
      ...overrides,
    },
  })
}

describe('ReaderTextBody', () => {
  it('renders the chapter title when enabled', () => {
    const wrapper = mountBody()

    expect(wrapper.find('h2').text()).toBe('第一章')
    expect(wrapper.find('article').attributes('style')).toContain('720px')
  })

  it('hides the chapter title when disabled', () => {
    const wrapper = mountBody({ showChapterTitle: false })

    expect(wrapper.find('h2').exists()).toBe(false)
  })

  it('renders paragraph offsets and highlight/search styles', () => {
    const highlightFill = vi.fn(() => 'rgb(255, 0, 0)')
    const wrapper = mountBody({ highlightFill })

    const paragraph = wrapper.find('p')
    expect(paragraph.attributes('data-text-start')).toBe('10')
    expect(paragraph.attributes('style')).toContain('margin-bottom: 1.2em')
    expect(paragraph.attributes('style')).toContain('text-indent: 2em')

    const spans = wrapper.findAll('span')
    expect(spans[1]!.attributes('style')).toContain('background-color: rgb(255, 0, 0)')
    expect(spans[2]!.attributes('data-search-match')).toBe('true')
    expect(spans[2]!.attributes('style')).toBeUndefined()
    expect(highlightFill).toHaveBeenCalledWith('yellow')
  })
})
