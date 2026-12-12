import { mount } from '@vue/test-utils'
import { describe, expect, it, vi } from 'vitest'

import WriterSettingsPanel from '@/features/writer/components/WriterSettingsPanel.vue'
import {
  DEFAULT_WRITER_TYPOGRAPHY,
  type WriterTypography,
} from '@/features/writer/composables/useWriterTypography'
import { DEFAULT_WRITER_VIEW_SETTINGS } from '@/features/writer/composables/useWriterViewSettings'
import type { WriterFont } from '@/types/app'

vi.mock('@/platform/dialog', () => ({
  open: vi.fn(async () => null),
}))

function makeFont(index: number): WriterFont {
  return {
    id: `font-${index}`,
    name: `字体 ${String(index).padStart(2, '0')}`,
    relativePath: `fonts/${index}.ttf`,
    format: 'ttf',
    sizeBytes: 1024,
    createdAt: '2026-01-01T00:00:00Z',
  }
}

function mountPanel(fonts: WriterFont[], typography: WriterTypography = DEFAULT_WRITER_TYPOGRAPHY) {
  return mount(WriterSettingsPanel, {
    props: {
      tab: 'font',
      view: DEFAULT_WRITER_VIEW_SETTINGS,
      typography,
      fonts,
      fontsLoading: false,
      fontsError: null,
      typewriterMode: false,
      focusMode: false,
    },
  })
}

describe('WriterSettingsPanel 字体列表', () => {
  it('字体很多时列表限高滚动，不把后面的设置一直往下推', () => {
    const wrapper = mountPanel(Array.from({ length: 12 }, (_, index) => makeFont(index + 1)))
    const scroll = wrapper.find('.max-h-64')

    expect(scroll.exists()).toBe(true)
    expect(scroll.classes()).toContain('overflow-y-auto')
    expect(scroll.findAll('button')).toHaveLength(12)
    wrapper.unmount()
  })

  it('搜索框按名称过滤导入字体', async () => {
    const wrapper = mountPanel([makeFont(1), makeFont(2), makeFont(3)])
    await wrapper.find('input[type="search"]').setValue('02')

    const list = wrapper.find('.max-h-64')
    expect(list.findAll('button')).toHaveLength(1)
    expect(list.text()).toContain('字体 02')
    expect(list.text()).not.toContain('字体 01')
    wrapper.unmount()
  })

  it('没有匹配字体时显示空状态', async () => {
    const wrapper = mountPanel([makeFont(1), makeFont(2)])
    await wrapper.find('input[type="search"]').setValue('不存在')

    expect(wrapper.find('.max-h-64').exists()).toBe(false)
    expect(wrapper.text()).toContain('没有匹配的字体')
    wrapper.unmount()
  })

  it('没有导入字体时不显示搜索框', () => {
    const wrapper = mountPanel([])

    expect(wrapper.find('input[type="search"]').exists()).toBe(false)
    expect(wrapper.text()).toContain('导入字体')
    wrapper.unmount()
  })
})
