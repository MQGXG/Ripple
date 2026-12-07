import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import ReaderFooter from '@/features/reader/components/ReaderFooter.vue'

function mountFooter(overrides: Record<string, unknown> = {}) {
  return mount(ReaderFooter, {
    props: {
      companion: false,
      chromeVisible: true,
      loading: false,
      mode: 'text',
      pdfPageInput: '1',
      pdfPageCount: 10,
      currentLabel: '第一章',
      textWordCount: 1200,
      fileSize: 2048,
      pdfZoomLabel: '100%',
      percentLabel: '12%',
      modeLabel: 'TXT / Markdown',
      ...overrides,
    },
  })
}

describe('ReaderFooter', () => {
  it('renders text mode metadata and emits paging events', async () => {
    const wrapper = mountFooter()
    const text = wrapper.text()

    expect(text).toContain('第一章')
    expect(text).toContain('1,200 字')
    expect(text).toContain('2.0 KB')
    expect(text).toContain('TXT / Markdown')

    const buttons = wrapper.findAll('button')
    await buttons[0]!.trigger('click')
    await buttons[buttons.length - 1]!.trigger('click')

    expect(wrapper.emitted('prev')).toHaveLength(1)
    expect(wrapper.emitted('next')).toHaveLength(1)
  })

  it('renders the PDF page input and zoom controls', async () => {
    const wrapper = mountFooter({ mode: 'pdf' })
    const input = wrapper.find('input')

    expect(input.element.value).toBe('1')
    await input.setValue('3')
    expect(wrapper.emitted('update:pdfPageInput')?.[0]).toEqual(['3'])

    await input.trigger('keydown.enter')
    expect(wrapper.emitted('commitPage')).toHaveLength(1)

    const zoomButtons = wrapper.findAll('button[aria-label="缩小 PDF"], button[aria-label="放大 PDF"]')
    await zoomButtons[0]!.trigger('click')
    await zoomButtons[1]!.trigger('click')
    expect(wrapper.emitted('zoomOut')).toHaveLength(1)
    expect(wrapper.emitted('zoomIn')).toHaveLength(1)
  })

  it('hides companion-only metadata', () => {
    const wrapper = mountFooter({ companion: true })

    expect(wrapper.text()).not.toContain('UTF-8')
    expect(wrapper.text()).not.toContain('TXT / Markdown')
  })
})
