import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'

import WriterTypingEffects from '@/features/writer/components/WriterTypingEffects.vue'

afterEach(() => {
  vi.unstubAllGlobals()
})

function mountEffects() {
  return mount(WriterTypingEffects)
}

describe('WriterTypingEffects', () => {
  it('spawns particles around the caret', async () => {
    const wrapper = mountEffects()
    wrapper.vm.spawn(120, 240, 'confetti')

    await wrapper.vm.$nextTick()

    const anchors = wrapper.findAll('.writer-typing-anchor')
    expect(anchors).toHaveLength(17)
    expect(wrapper.findAll('.writer-typing-confetti')).toHaveLength(16)
    expect(anchors[0].attributes('style')).toContain('left: 120px')
    expect(anchors[0].attributes('style')).toContain('top: 240px')
    wrapper.unmount()
  })

  it('adds one caret glow for every spawn', async () => {
    const wrapper = mountEffects()
    wrapper.vm.spawn(10, 20, 'bubbles')
    wrapper.vm.spawn(30, 40, 'ink')

    await wrapper.vm.$nextTick()

    expect(wrapper.findAll('.writer-typing-caret-glow')).toHaveLength(2)
    expect(wrapper.findAll('.writer-typing-bubbles')).toHaveLength(9)
    expect(wrapper.findAll('.writer-typing-ink')).toHaveLength(3)
    wrapper.unmount()
  })

  it('gives bubbles a sway offset for the floating motion', async () => {
    const wrapper = mountEffects()
    wrapper.vm.spawn(10, 20, 'bubbles')

    await wrapper.vm.$nextTick()

    const style = wrapper.find('.writer-typing-bubbles').attributes('style') ?? ''
    expect(style).toContain('--sway')
    expect(style).toContain('--size')
    wrapper.unmount()
  })

  it('does nothing when effects are off', async () => {
    const wrapper = mountEffects()
    wrapper.vm.spawn(10, 20, 'none')

    await wrapper.vm.$nextTick()

    expect(wrapper.findAll('.writer-typing-anchor')).toHaveLength(0)
    wrapper.unmount()
  })

  it('renders one echo glyph for inserted text', async () => {
    const wrapper = mountEffects()
    wrapper.vm.spawn(10, 20, 'echo', '回声')

    await wrapper.vm.$nextTick()

    expect(wrapper.findAll('.writer-typing-echo')).toHaveLength(1)
    expect(wrapper.text()).toContain('回声')
    wrapper.unmount()
  })

  it('still renders when the system prefers reduced motion', async () => {
    vi.stubGlobal(
      'matchMedia',
      vi.fn(() => ({
        matches: true,
        media: '(prefers-reduced-motion: reduce)',
        onchange: null,
        addEventListener: vi.fn(),
        removeEventListener: vi.fn(),
        addListener: vi.fn(),
        removeListener: vi.fn(),
        dispatchEvent: vi.fn(),
      })),
    )
    const wrapper = mountEffects()
    wrapper.vm.spawn(10, 20, 'galaxy')

    await wrapper.vm.$nextTick()

    // 特效由用户主动开启；系统减少动态效果只缩短 CSS 动画时长，不能直接消失。
    expect(wrapper.findAll('.writer-typing-anchor').length).toBeGreaterThan(0)
    wrapper.unmount()
  })
})
