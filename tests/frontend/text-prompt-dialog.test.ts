import { mount } from '@vue/test-utils'
import { nextTick } from 'vue'
import { afterEach, describe, expect, it } from 'vitest'

import TextPromptDialog from '@/components/ui/TextPromptDialog.vue'

function mountDialog(overrides: Record<string, unknown> = {}) {
  return mount(TextPromptDialog, {
    attachTo: document.body,
    props: {
      open: true,
      title: '重命名章节',
      initialValue: '旧标题',
      ...overrides,
    },
    global: { stubs: { teleport: true } },
  })
}

describe('TextPromptDialog', () => {
  afterEach(() => {
    document.body.innerHTML = ''
  })
  it('打开时显示初始值并聚焦输入框', async () => {
    const wrapper = mountDialog()
    await nextTick()

    const input = wrapper.get('input').element as HTMLInputElement
    expect(input.value).toBe('旧标题')
    expect(document.activeElement).toBe(input)
  })

  it('Enter 提交去除首尾空格的值', async () => {
    const wrapper = mountDialog()
    const input = wrapper.get('input')

    await input.setValue('  新标题  ')
    await input.trigger('keydown', { key: 'Enter' })

    expect(wrapper.emitted('confirm')?.[0]).toEqual(['新标题'])
  })

  it('空值禁用确定按钮', async () => {
    const wrapper = mountDialog({ initialValue: '' })
    const input = wrapper.get('input')

    expect(wrapper.findAll('button').at(-1)!.attributes('disabled')).toBeDefined()

    await input.setValue('   ')
    expect(wrapper.findAll('button').at(-1)!.attributes('disabled')).toBeDefined()

    await input.setValue('标题')
    await nextTick()
    expect(wrapper.findAll('button').at(-1)!.attributes('disabled')).toBeUndefined()
  })

  it('Esc 与遮罩点击关闭', async () => {
    const wrapper = mountDialog()

    await wrapper.get('input').trigger('keydown', { key: 'Escape' })
    await wrapper.get('.fixed').trigger('click')

    expect(wrapper.emitted('close')).toHaveLength(2)
  })

  it('open 为 false 时不渲染', () => {
    const wrapper = mountDialog({ open: false })

    expect(wrapper.find('[role="dialog"]').exists()).toBe(false)
  })
})
