import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it } from 'vitest'

import WriterSensitiveImportDialog from '@/features/writer/components/WriterSensitiveImportDialog.vue'

enableAutoUnmount(afterEach)

function mountDialog() {
  return mount(WriterSensitiveImportDialog, {
    props: { open: true },
    global: { stubs: { teleport: true } },
  })
}

describe('WriterSensitiveImportDialog', () => {
  it('parses lines and separators while ignoring comments and invalid words', async () => {
    const wrapper = mountDialog()

    await wrapper
      .get('textarea')
      .setValue('# 注释行\n甲词，乙词\n// 另一种注释\n\n丙词;丁词、x\n戊词')

    const button = wrapper.findAll('button').find((item) => item.text().startsWith('导入'))
    expect(button?.text()).toContain('5 条')

    await button?.trigger('click')

    expect(wrapper.emitted('import')).toEqual([[['甲词', '乙词', '丙词', '丁词', '戊词']]])
    expect(wrapper.emitted('close')).toHaveLength(1)
  })

  it('deduplicates repeated words', async () => {
    const wrapper = mountDialog()

    await wrapper.get('textarea').setValue('甲词\n甲词\n乙词')

    await wrapper
      .findAll('button')
      .find((item) => item.text().startsWith('导入'))
      ?.trigger('click')

    expect(wrapper.emitted('import')).toEqual([[['甲词', '乙词']]])
  })

  it('disables importing when nothing valid is entered', async () => {
    const wrapper = mountDialog()

    await wrapper.get('textarea').setValue('# 只有注释\nx')

    const button = wrapper.findAll('button').find((item) => item.text() === '导入')
    expect((button?.element as HTMLButtonElement).disabled).toBe(true)
  })

  it('closes on Escape and cancel', async () => {
    const wrapper = mountDialog()

    await wrapper.get('[role="dialog"]').trigger('keydown', { key: 'Escape' })
    await wrapper.findAll('button').find((item) => item.text() === '取消')?.trigger('click')

    expect(wrapper.emitted('close')).toHaveLength(2)
  })
})
