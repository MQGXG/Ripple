import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import ReaderRulerOverlay from '@/features/reader/components/ReaderRulerOverlay.vue'

function mountOverlay(overrides: Record<string, unknown> = {}) {
  return mount(ReaderRulerOverlay, {
    props: {
      enabled: true,
      mode: 'text',
      rulerTop: 120,
      rulerHeight: 60,
      dimOpacity: 0.2,
      transitionEnabled: true,
      companion: false,
      chromeVisible: true,
      chromePinned: false,
      ...overrides,
    },
  })
}

describe('ReaderRulerOverlay', () => {
  it('renders nothing when the ruler is disabled', () => {
    const wrapper = mountOverlay({ enabled: false })

    expect(wrapper.find('[data-reader-ruler]').exists()).toBe(false)
  })

  it('renders only the focus band in text mode', () => {
    const wrapper = mountOverlay()
    const band = wrapper.find('[data-reader-ruler]')

    expect(band.exists()).toBe(true)
    expect(band.attributes('style')).toContain('top: 120px')
    expect(wrapper.findAll('[aria-hidden="true"]')).toHaveLength(2)
  })

  it('renders top and bottom masks outside text mode', () => {
    const wrapper = mountOverlay({ mode: 'epub' })

    expect(wrapper.findAll('[aria-hidden="true"]')).toHaveLength(4)
  })

  it('reveals the toolbar from the top hotspot and button', async () => {
    const wrapper = mountOverlay({ chromeVisible: false })

    await wrapper.find('[data-ruler-hotspot]').trigger('mouseenter')
    expect(wrapper.emitted('reveal')?.[0]).toEqual([1200])

    const button = wrapper.find('[data-ruler-reveal]')
    await button.trigger('click')
    expect(wrapper.emitted('reveal')?.[1]).toEqual([0])
  })

  it('hides the hotspot in companion windows and the button when pinned', () => {
    const companion = mountOverlay({ companion: true, chromeVisible: false })
    expect(companion.find('[data-ruler-hotspot]').exists()).toBe(false)

    const pinned = mountOverlay({ chromePinned: true, chromeVisible: false })
    expect(pinned.find('[data-ruler-hotspot]').exists()).toBe(false)
    expect(pinned.find('[data-ruler-reveal]').exists()).toBe(false)
  })
})
