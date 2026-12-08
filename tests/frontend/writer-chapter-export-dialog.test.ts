import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'

import ChapterExportDialog from '@/features/writer/components/ChapterExportDialog.vue'

describe('ChapterExportDialog', () => {
  it('默认导出 TXT，并提交文件名与格式', async () => {
    const wrapper = mount(ChapterExportDialog, {
      props: { open: true, title: '第一章' },
    })

    expect(wrapper.text()).toContain('导出章节')
    expect((wrapper.get('input[type="text"]').element as HTMLInputElement).value).toBe('第一章')

    await wrapper.get('input[type="text"]').setValue('新的章节名')
    await wrapper.get('input[value="md"]').setValue()

    const confirm = wrapper.findAll('button').find((button) => button.text() === '确定')
    await confirm!.trigger('click')

    expect(wrapper.emitted('submit')?.[0]).toEqual([
      { filename: '新的章节名', format: 'md' },
    ])
  })

  it('文件名为空时禁用确定', async () => {
    const wrapper = mount(ChapterExportDialog, {
      props: { open: true, title: '第一章' },
    })

    await wrapper.get('input[type="text"]').setValue('')

    const confirm = wrapper.findAll('button').find((button) => button.text() === '确定')
    expect(confirm?.attributes('disabled')).toBeDefined()
  })
})
