import { mount } from '@vue/test-utils'
import { describe, expect, it, vi } from 'vitest'

import WriterSettingsPanel from '@/features/writer/components/WriterSettingsPanel.vue'
import {
  DEFAULT_WRITER_TYPOGRAPHY,
  type WriterTypography,
} from '@/features/writer/composables/useWriterTypography'
import { DEFAULT_WRITER_VIEW_SETTINGS } from '@/features/writer/composables/useWriterViewSettings'
import { DEFAULT_WRITER_FEEDBACK_SETTINGS } from '@/features/writer/composables/useWriterFeedbackSettings'
import type { WriterFont, WriterSound } from '@/types/app'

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
      feedback: DEFAULT_WRITER_FEEDBACK_SETTINGS,
      sounds: [],
      soundsLoading: false,
      soundsImporting: false,
      soundsError: null,
      typewriterMode: false,
      focusMode: false,
    },
  })
}

function mountFeedbackPanel(
  feedback = DEFAULT_WRITER_FEEDBACK_SETTINGS,
  sounds: WriterSound[] = [],
) {
  return mount(WriterSettingsPanel, {
    props: {
      tab: 'display',
      view: DEFAULT_WRITER_VIEW_SETTINGS,
      typography: DEFAULT_WRITER_TYPOGRAPHY,
      fonts: [],
      fontsLoading: false,
      fontsError: null,
      feedback,
      sounds,
      soundsLoading: false,
      soundsImporting: false,
      soundsError: null,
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

describe('WriterSettingsPanel 码字反馈', () => {
  it('音效关闭时只显示总开关，开启后显示音色与滑杆', async () => {
    const wrapper = mountFeedbackPanel()
    const switchButton = wrapper.get('[aria-label="码字音效"]')

    expect(wrapper.find('[aria-label="音效选择"]').exists()).toBe(false)

    await switchButton.trigger('click')

    const update = wrapper.emitted('update:feedback')?.at(-1)?.[0] as
      | { soundEnabled: boolean }
      | undefined
    expect(update?.soundEnabled).toBe(true)
    wrapper.unmount()
  })

  it('开启音效后显示内置音色、导入音效与音量速度', () => {
    const wrapper = mountFeedbackPanel({
      ...DEFAULT_WRITER_FEEDBACK_SETTINGS,
      soundEnabled: true,
    })

    expect(wrapper.get('[aria-label="音效选择"]').text()).toContain('钢琴')
    expect(wrapper.get('[aria-label="音效选择"]').text()).toContain('打字机')
    expect(wrapper.find('[aria-label="音效音量"]').exists()).toBe(true)
    expect(wrapper.find('[aria-label="音效播放速度"]').exists()).toBe(true)
    expect(wrapper.text()).toContain('导入音效')
    wrapper.unmount()
  })

  it('选择导入音效并可删除，切换特效会发出更新', async () => {
    const sound: WriterSound = {
      id: 'sound-1',
      name: '雨声',
      relativePath: 'sounds/sound-1.ogg',
      format: 'ogg',
      sizeBytes: 1024,
      createdAt: '2026-01-01T00:00:00Z',
    }
    const wrapper = mountFeedbackPanel(
      {
        ...DEFAULT_WRITER_FEEDBACK_SETTINGS,
        soundEnabled: true,
        soundPreset: 'custom:sound-1',
      },
      [sound],
    )

    expect(wrapper.get('[aria-label="音效选择"]').text()).toContain('雨声')

    await wrapper.get('[aria-label="码字特效"]').setValue('bubbles')
    const effectUpdate = wrapper.emitted('update:feedback')?.at(-1)?.[0] as
      | { effectPreset: string }
      | undefined
    expect(effectUpdate?.effectPreset).toBe('bubbles')

    vi.spyOn(window, 'confirm').mockReturnValue(true)
    const deleteButton = wrapper
      .findAll('button')
      .find((button) => button.text().includes('删除「雨声」'))
    expect(deleteButton).toBeTruthy()
    await deleteButton?.trigger('click')
    expect(wrapper.emitted('delete-sound')?.[0]?.[0]).toBe('sound-1')
    wrapper.unmount()
  })
})
