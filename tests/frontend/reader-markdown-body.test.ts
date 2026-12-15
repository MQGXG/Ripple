import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import ReaderMarkdownBody from '@/features/reader/components/ReaderMarkdownBody.vue'
import { parseMarkdownBlocks } from '@/features/reader/services/markdownReader'
import { renderMarkdownBlocks } from '@/features/reader/services/markdownSegments'

function mountBody(source: string, fill = 'rgb(1, 2, 3)') {
  const blocks = renderMarkdownBlocks(parseMarkdownBlocks(source), [], null)

  return mount(ReaderMarkdownBody, {
    props: {
      blocks,
      highlightFill: (color: string | null) => (color ? fill : 'transparent'),
      paragraphSpacing: 1.2,
    },
  })
}

describe('ReaderMarkdownBody', () => {
  it('renders headings, paragraphs and inline styles', () => {
    const wrapper = mountBody('# 大标题\n\n## 小节\n\n正文 **加粗** 与 `代码`\n')

    expect(wrapper.find('h1').text()).toBe('大标题')
    expect(wrapper.find('h2').text()).toBe('小节')
    expect(wrapper.find('p').text()).toContain('正文 加粗 与 代码')
    expect(wrapper.find('p .font-semibold').text()).toBe('加粗')
    expect(wrapper.find('p code, p .font-mono').text()).toBe('代码')
  })

  it('renders GFM tables with header cells', () => {
    const wrapper = mountBody('| 名称 | 值 |\n|---|---|\n| a | `b` |\n')

    expect(wrapper.find('table').exists()).toBe(true)
    expect(wrapper.findAll('th')).toHaveLength(2)
    expect(wrapper.findAll('td')).toHaveLength(2)
    expect(wrapper.find('td .font-mono').text()).toBe('b')
  })

  it('wraps table cells inside the reading width instead of overflowing', () => {
    const wrapper = mountBody('| 路径 | 说明 |\n|---|---|\n| a/very/long/path | 长文本 |\n')
    const table = wrapper.find('table')
    const cells = wrapper.findAll('th, td')

    // 固定布局 + 任意断行：长路径与长说明在单元格内换行，不撑出横向滚动。
    expect(table.classes()).toContain('table-fixed')
    expect(cells.every((cell) => cell.classes().includes('break-words'))).toBe(true)
  })

  it('renders fenced code blocks as preformatted text', () => {
    const wrapper = mountBody('```ts\nconst a = 1\n```\n')

    expect(wrapper.find('pre').exists()).toBe(true)
    expect(wrapper.find('pre code').text()).toBe('const a = 1')
  })

  it('exposes original offsets on visible runs for selection mapping', () => {
    const source = '正文 **加粗** 结束'
    const wrapper = mountBody(source)
    const starts = wrapper
      .findAll('[data-run-start]')
      .map((element) => Number(element.attributes('data-run-start')))
      .filter((value) => !Number.isNaN(value))

    // 最后一个 run 含前导空格，起始偏移仍是原文位置。
    expect(starts).toEqual([0, source.indexOf('加粗'), source.indexOf('结束') - 1])
  })

  it('renders nested lists and task states', () => {
    const wrapper = mountBody('- [x] 已完成\n- [ ] 未完成\n')

    expect(wrapper.findAll('li')).toHaveLength(2)
    expect(wrapper.text()).toContain('☑')
    expect(wrapper.text()).toContain('☐')
  })

  it('applies highlight fill from the reader palette', () => {
    const blocks = renderMarkdownBlocks(
      parseMarkdownBlocks('正文 **加粗** 结束'),
      [{ start: 5, end: 7, color: 'yellow' }],
      null,
    )
    const wrapper = mount(ReaderMarkdownBody, {
      props: {
        blocks,
        highlightFill: () => 'rgb(9, 9, 9)',
        paragraphSpacing: 1.2,
      },
    })
    const highlighted = wrapper
      .findAll('span')
      .find((element) => element.attributes('style')?.includes('rgb(9, 9, 9)'))

    expect(highlighted?.text()).toBe('加粗')
  })
})
