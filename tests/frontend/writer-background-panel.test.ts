import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'

import WriterBackgroundPanel from '@/features/writer/components/WriterBackgroundPanel.vue'
import type { WriterBackground } from '@/types/app'

function defaultState(): WriterBackground {
  return {
    enabled: false,
    light: { relativePath: null, opacity: 0.25, fill: 'cover', blur: 0 },
    dark: { relativePath: null, opacity: 0.25, fill: 'cover', blur: 0 },
  }
}

// vi.hoisted 内不能引用模块 import，因此用带 value 的普通对象模拟 ref 形状。
const { service } = vi.hoisted(() => ({
  service: {
    state: { value: {} as ReturnType<typeof defaultState> },
    busy: false,
    preview: vi.fn(),
    previewPair: vi.fn(),
    save: vi.fn(async () => ({})),
    chooseImage: vi.fn(async () => null),
    clearImage: vi.fn(async () => ({})),
    reset: vi.fn(async () => ({})),
  },
}))

vi.mock('@/features/writer/services/writerBackground', () => ({
  useWriterBackground: () => service,
}))

describe('WriterBackgroundPanel', () => {
  beforeEach(() => {
    service.state.value = defaultState()
    service.preview.mockClear()
    service.previewPair.mockClear()
    service.save.mockClear()
    service.chooseImage.mockClear()
    service.clearImage.mockClear()
    service.reset.mockClear()
  })

  it('shows the file name and disables the switch without an image', () => {
    const wrapper = mount(WriterBackgroundPanel)

    expect(wrapper.text()).toContain('未选择图片')
    expect(wrapper.text()).toContain('启用码字台背景图')
    expect(wrapper.get('[role="switch"]').attributes('disabled')).toBeDefined()
  })

  it('switches the enable state and chooses an image for the selected side', async () => {
    service.state.value = {
      ...defaultState(),
      enabled: true,
      light: {
        relativePath: 'backgrounds/writer-light.png',
        opacity: 0.4,
        fill: 'tile',
        blur: 6,
      },
    }
    const wrapper = mount(WriterBackgroundPanel)

    expect(wrapper.text()).toContain('writer-light.png')
    expect(wrapper.text()).toContain('更换')

    const sideButton = wrapper.findAll('button').find((button) => button.text() === '暗色')
    await sideButton?.trigger('click')

    // 切到暗色侧后未选图，按钮从「更换」变成「选择」，需重新取 DOM。
    const choose = wrapper.findAll('button').find((button) => button.text() === '选择')
    await choose?.trigger('click')
    expect(service.chooseImage).toHaveBeenCalledWith('dark')

    await wrapper.get('[role="switch"]').trigger('click')
    expect(service.previewPair).toHaveBeenCalledWith({ enabled: false })
    expect(service.save).toHaveBeenCalled()
  })

  it('previews opacity and commits on change, and persists the fill mode', async () => {
    service.state.value = {
      ...defaultState(),
      light: {
        relativePath: 'backgrounds/writer-light.png',
        opacity: 0.4,
        fill: 'cover',
        blur: 0,
      },
    }
    const wrapper = mount(WriterBackgroundPanel)
    const ranges = wrapper.findAll('input[type="range"]')

    await ranges[0]!.setValue('75')
    expect(service.preview).toHaveBeenCalledWith('light', { opacity: 0.75 })
    await ranges[0]!.trigger('change')
    expect(service.save).toHaveBeenCalled()

    const fill = wrapper.findAll('button').find((button) => button.text() === '平铺')
    await fill?.trigger('click')
    expect(service.preview).toHaveBeenCalledWith('light', { fill: 'tile' })
  })

  it('resets to defaults from the panel', async () => {
    const wrapper = mount(WriterBackgroundPanel)
    const resetButton = wrapper
      .findAll('button')
      .find((button) => button.text() === '恢复默认')

    await resetButton?.trigger('click')
    expect(service.reset).toHaveBeenCalled()
  })
})
