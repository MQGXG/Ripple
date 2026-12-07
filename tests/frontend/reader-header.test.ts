import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import ReaderHeader from '@/features/reader/components/ReaderHeader.vue'

const stubs = {
  RouterLink: { template: '<a><slot /></a>' },
}

function mountHeader(overrides: Record<string, unknown> = {}) {
  return mount(ReaderHeader, {
    props: {
      companion: false,
      detached: false,
      loading: false,
      chromeVisible: true,
      title: '观澜',
      contentColorEnabled: false,
      chromePinned: false,
      ...overrides,
    },
    global: { stubs },
  })
}

describe('ReaderHeader', () => {
  it('renders the main toolbar and emits actions', async () => {
    const wrapper = mountHeader()
    const buttons = wrapper.findAll('button')

    expect(wrapper.text()).toContain('观澜')
    expect(wrapper.text()).toContain('侧栏')
    expect(wrapper.text()).toContain('固定')

    for (const button of buttons) {
      await button.trigger('click')
    }

    expect(wrapper.emitted('sidebar')).toHaveLength(1)
    expect(wrapper.emitted('search')).toHaveLength(1)
    expect(wrapper.emitted('settings')).toHaveLength(1)
    expect(wrapper.emitted('more')).toHaveLength(1)
    expect(wrapper.emitted('pin')).toHaveLength(1)
  })

  it('shows the dock action in detached windows', () => {
    const wrapper = mountHeader({ detached: true })
    const text = wrapper.text()

    expect(text).toContain('收回主窗')
    expect(text).not.toContain('← 书库')
  })

  it('renders the compact companion header', async () => {
    const wrapper = mountHeader({ companion: true, title: '' })
    const buttons = wrapper.findAll('button')

    expect(wrapper.text()).toContain('伴读')
    for (const button of buttons) {
      await button.trigger('click')
    }

    expect(wrapper.emitted('dock')).toHaveLength(1)
    expect(wrapper.emitted('settings')).toHaveLength(1)
  })

  it('marks content coloring as pressed', () => {
    const wrapper = mountHeader({ contentColorEnabled: true })
    const colored = wrapper.find('button[aria-label="内容上色"]')

    expect(colored.attributes('aria-pressed')).toBe('true')
  })
})
