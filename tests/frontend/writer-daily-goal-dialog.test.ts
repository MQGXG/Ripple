import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it } from 'vitest'

import WriterDailyGoalDialog from '@/features/writer/components/WriterDailyGoalDialog.vue'

enableAutoUnmount(afterEach)

function mountDialog(overrides: Record<string, unknown> = {}) {
  return mount(WriterDailyGoalDialog, {
    props: { open: true, initialGoal: 4000, ...overrides },
    global: { stubs: { teleport: true } },
  })
}

describe('WriterDailyGoalDialog', () => {
  it('prefills the current goal', () => {
    const wrapper = mountDialog()

    expect(wrapper.get('[role="dialog"]').attributes('aria-label')).toBe('设置每日码字计划')
    expect((wrapper.get('input').element as HTMLInputElement).value).toBe('4000')
  })

  it('saves the normalized target', async () => {
    const wrapper = mountDialog()

    await wrapper.get('input').setValue('2500')
    await wrapper.findAll('button').find((button) => button.text() === '保存')?.trigger('click')

    expect(wrapper.emitted('save')).toEqual([[2500]])
  })

  it('clamps values below and above the allowed range', async () => {
    const wrapper = mountDialog()
    const save = () => wrapper.findAll('button').find((button) => button.text() === '保存')

    await wrapper.get('input').setValue('50')
    await save()?.trigger('click')
    expect(wrapper.emitted('save')?.[0]).toEqual([100])

    await wrapper.get('input').setValue('999999')
    await save()?.trigger('click')
    expect(wrapper.emitted('save')?.[1]).toEqual([100000])
  })

  it('disables saving when the input is empty', async () => {
    const wrapper = mountDialog()

    await wrapper.get('input').setValue('')

    const button = wrapper.findAll('button').find((item) => item.text() === '保存')
    expect((button?.element as HTMLButtonElement).disabled).toBe(true)
  })

  it('emits close from the cancel button and Escape', async () => {
    const wrapper = mountDialog()

    await wrapper.findAll('button').find((button) => button.text() === '取消')?.trigger('click')
    await wrapper.get('input').trigger('keydown', { key: 'Escape' })

    expect(wrapper.emitted('close')).toHaveLength(2)
  })
})
