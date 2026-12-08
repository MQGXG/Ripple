import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'

import WriterFolderPicker from '@/features/writer/components/WriterFolderPicker.vue'
import type { DocumentFolder } from '@/types/app'

function folder(overrides: Partial<DocumentFolder>): DocumentFolder {
  return {
    id: 'folder',
    workId: 'work-1',
    parentId: null,
    name: '分组',
    sortOrder: 0,
    documentCount: 0,
    createdAt: '2026-12-09T00:00:00Z',
    updatedAt: '2026-12-09T00:00:00Z',
    ...overrides,
  }
}

const folders = [
  folder({ id: 'vol-1', name: '第一卷', sortOrder: 1 }),
  folder({ id: 'sub-1', name: '设定集', parentId: 'vol-1', sortOrder: 2 }),
  folder({ id: 'vol-2', name: '第二卷', sortOrder: 3 }),
]

describe('WriterFolderPicker', () => {
  it('lists volumes and nested folders with depth and marks the current group', () => {
    const wrapper = mount(WriterFolderPicker, {
      props: { open: true, folders, currentFolderId: 'sub-1' },
    })

    const child = wrapper.findAll('button').find((button) => button.text().includes('设定集'))
    expect(child).toBeDefined()
    expect(child?.get('span').attributes('style')).toContain('padding-left: 16px')

    expect(wrapper.text()).toContain('分卷')
    expect(wrapper.text()).toContain('文件夹')
    expect(child?.attributes('aria-current')).toBe('true')
    expect(wrapper.text()).toContain('当前')
  })

  it('emits the picked group id, including ungrouped', () => {
    const wrapper = mount(WriterFolderPicker, {
      props: { open: true, folders, currentFolderId: null },
    })

    wrapper
      .findAll('button')
      .find((button) => button.text().includes('未分组'))
      ?.trigger('click')
    wrapper
      .findAll('button')
      .find((button) => button.text().includes('设定集'))
      ?.trigger('click')

    expect(wrapper.emitted('pick')).toEqual([[null], ['sub-1']])
  })

  it('closes from the cancel button, the overlay and Escape', async () => {
    const wrapper = mount(WriterFolderPicker, {
      props: { open: true, folders, currentFolderId: null },
    })

    wrapper.findAll('button').find((button) => button.text() === '取消')?.trigger('click')
    await wrapper.get('.fixed.inset-0').trigger('click')
    window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }))

    expect(wrapper.emitted('close')).toHaveLength(3)
  })
})
