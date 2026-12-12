import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const { getSetting, setSetting } = vi.hoisted(() => ({
  getSetting: vi.fn(),
  setSetting: vi.fn(),
}))

vi.mock('@/services/settings', () => ({
  getSetting,
  setSetting,
  SettingsKeys: {
    writerSensitiveWords: 'ui.writer.sensitiveWords',
  },
}))

import { notices, notify } from '@/composables/useNotice'
import WriterSensitiveWordsDialog from '@/features/writer/components/WriterSensitiveWordsDialog.vue'
import { useWriterSensitiveWords } from '@/features/writer/composables/useWriterSensitiveWords'

enableAutoUnmount(afterEach)

function mountDialog() {
  const controller = useWriterSensitiveWords()
  const wrapper = mount(WriterSensitiveWordsDialog, {
    props: { open: true, controller },
    global: { stubs: { teleport: true } },
  })

  return { wrapper, controller }
}

describe('WriterSensitiveWordsDialog', () => {
  beforeEach(() => {
    getSetting.mockReset().mockReturnValue(null)
    setSetting.mockReset()
  })

  it('toggles real-time detection', async () => {
    const { wrapper, controller } = mountDialog()
    const toggle = wrapper.get('[role="switch"]')

    expect(toggle.attributes('aria-checked')).toBe('false')

    await toggle.trigger('click')
    await wrapper.vm.$nextTick()

    expect(controller.settings.value.enabled).toBe(true)
    expect(wrapper.get('[role="switch"]').attributes('aria-checked')).toBe('true')
  })

  it('adds and removes a custom word', async () => {
    const { wrapper, controller } = mountDialog()

    await wrapper.get('input[placeholder="输入单个敏感词，回车添加"]').setValue('我的雷点')
    await wrapper.findAll('button').find((button) => button.text() === '添加')?.trigger('click')

    expect(controller.settings.value.customWords).toEqual([{ word: '我的雷点', category: 'other' }])
    expect(wrapper.text()).toContain('我的雷点')

    await wrapper.get('[aria-label="移除 我的雷点"]').trigger('click')

    expect(controller.settings.value.customWords).toEqual([])
  })

  it('rejects duplicate and too-short words with a message', async () => {
    const { wrapper } = mountDialog()
    const input = wrapper.get('input[placeholder="输入单个敏感词，回车添加"]')

    await input.setValue('x')
    await wrapper.findAll('button').find((button) => button.text() === '添加')?.trigger('click')
    expect(wrapper.text()).toContain('2–128')

    await input.setValue('赌博')
    await wrapper.findAll('button').find((button) => button.text() === '添加')?.trigger('click')
    expect(wrapper.text()).toContain('已在内置词库中')
  })

  it('imports multiple words through the import dialog', async () => {
    notify.clear()
    const { wrapper, controller } = mountDialog()

    await wrapper.findAll('button').find((button) => button.text() === '批量导入')?.trigger('click')
    await wrapper.get('[data-writer-sensitive-import] textarea').setValue('甲词\n乙词\n甲词')
    await wrapper
      .findAll('button')
      .find((button) => button.text().startsWith('导入'))
      ?.trigger('click')

    expect(controller.settings.value.customWords.map((item) => item.word)).toEqual(['甲词', '乙词'])
    expect(notices.value.map((item) => item.message)).toContain('已导入 2 条自定义词')
    notify.clear()
  })

  it('toggles a builtin word and enables or disables the whole library', async () => {
    const { wrapper, controller } = mountDialog()
    const chip = wrapper.findAll('button').find((button) => button.text() === '色情')

    await chip?.trigger('click')

    expect(controller.isBuiltinDisabled('porn-01')).toBe(true)

    await wrapper.findAll('button').find((button) => button.text() === '全部启用')?.trigger('click')

    expect(controller.disabledBuiltinCount.value).toBe(0)

    await wrapper.findAll('button').find((button) => button.text() === '全部停用')?.trigger('click')

    expect(controller.disabledBuiltinCount.value).toBeGreaterThan(0)
  })

  it('can exclude the custom library from detection', async () => {
    const { wrapper, controller } = mountDialog()

    await wrapper.get('input[placeholder="输入单个敏感词，回车添加"]').setValue('甲词')
    await wrapper.findAll('button').find((button) => button.text() === '添加')?.trigger('click')

    const checkboxes = wrapper.findAll('input[type="checkbox"]')
    await checkboxes[1].setValue(false)

    expect(controller.settings.value.customEnabled).toBe(false)
    expect(controller.activeWords.value.some((item) => item.word === '甲词')).toBe(false)
  })

  it('updates the highlight color from the palette', async () => {
    const { wrapper, controller } = mountDialog()

    await wrapper.get('[aria-label="标记颜色 #5b8ff9"]').trigger('click')

    expect(controller.settings.value.highlightColor).toBe('#5b8ff9')
  })

  it('filters builtin words and closes from the footer', async () => {
    const { wrapper } = mountDialog()

    await wrapper.get('input[placeholder="搜索内置词"]').setValue('毒品')
    expect(wrapper.text()).toContain('毒品')
    expect(wrapper.text()).not.toContain('裸聊')

    await wrapper.get('[aria-label="关闭敏感词库"]').trigger('click')
    expect(wrapper.emitted('close')).toHaveLength(1)
  })
})
