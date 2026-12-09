import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'

const mocks = vi.hoisted(() => ({
  window: {
    isMaximized: vi.fn(),
    minimize: vi.fn(),
    toggleMaximize: vi.fn(),
    close: vi.fn(),
    onResized: vi.fn(),
  },
}))

vi.mock('@/platform/window', () => ({
  getCurrentWindow: () => mocks.window,
}))

vi.mock('@/features/reader/services/readerWindows', () => ({
  isTauriRuntime: () => true,
}))

import WindowTitleBar from '@/app/components/WindowTitleBar.vue'
import { useAppTitle } from '@/app/composables/useAppTitle'

describe('WindowTitleBar', () => {
  beforeEach(() => {
    useAppTitle().value = ''
    mocks.window.isMaximized.mockReset().mockResolvedValue(false)
    mocks.window.minimize.mockReset().mockResolvedValue(undefined)
    mocks.window.toggleMaximize.mockReset().mockResolvedValue(undefined)
    mocks.window.close.mockReset().mockResolvedValue(undefined)
    mocks.window.onResized.mockReset().mockResolvedValue(() => {})
  })

  it('renders the brand, a deep drag region and window controls', async () => {
    const wrapper = mount(WindowTitleBar)
    await flushPromises()

    expect(wrapper.get('header').attributes('data-tauri-drag-region')).toBe('deep')
    expect(wrapper.text()).toContain('Ripple 观澜')
    expect(wrapper.findAll('button').map((button) => button.attributes('aria-label'))).toEqual([
      '最小化',
      '最大化',
      '关闭',
    ])
  })

  it('delegates window actions to the Tauri window API', async () => {
    const wrapper = mount(WindowTitleBar)
    await flushPromises()

    await wrapper.get('[aria-label="最小化"]').trigger('click')
    await wrapper.get('[aria-label="最大化"]').trigger('click')
    await wrapper.get('[aria-label="关闭"]').trigger('click')

    expect(mocks.window.minimize).toHaveBeenCalledOnce()
    expect(mocks.window.toggleMaximize).toHaveBeenCalledOnce()
    expect(mocks.window.close).toHaveBeenCalledOnce()
  })

  it('swaps to the restore icon while maximized and follows resize events', async () => {
    mocks.window.isMaximized.mockResolvedValue(true)
    const wrapper = mount(WindowTitleBar)
    await flushPromises()

    expect(wrapper.find('[aria-label="还原"]').exists()).toBe(true)

    const resized = mocks.window.onResized.mock.calls[0]?.[0] as () => void
    mocks.window.isMaximized.mockResolvedValue(false)
    resized()
    await flushPromises()

    expect(wrapper.find('[aria-label="最大化"]').exists()).toBe(true)
  })

  it('centers the current page title without blocking window drag', async () => {
    useAppTitle().value = '长夜将明'
    const wrapper = mount(WindowTitleBar)
    await flushPromises()

    expect(wrapper.text()).toContain('长夜将明')

    const center = wrapper.get('header > div.absolute')
    expect(center.classes()).toContain('pointer-events-none')
    expect(center.get('span').classes()).toContain('truncate')
  })

  it('unsubscribes from resize events on unmount', async () => {
    const unlisten = vi.fn()
    mocks.window.onResized.mockResolvedValue(unlisten)
    const wrapper = mount(WindowTitleBar)
    await flushPromises()

    wrapper.unmount()

    expect(unlisten).toHaveBeenCalledOnce()
  })
})
