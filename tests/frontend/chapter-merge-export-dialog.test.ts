import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'

import ChapterMergeExportDialog from '@/features/writer/components/ChapterMergeExportDialog.vue'
import type { DocumentFolder, DocumentTreeItem } from '@/types/app'

const folder: DocumentFolder = {
  id: 'f1',
  workId: 'work-1',
  parentId: null,
  name: '第一卷',
  sortOrder: 0,
  documentCount: 2,
  createdAt: '2026-01-01T00:00:00Z',
  updatedAt: '2026-01-01T00:00:00Z',
}

function chapter(id: string, title: string, folderId: string | null): DocumentTreeItem {
  return {
    id,
    workId: 'work-1',
    folderId,
    title,
    wordCount: 100,
    sortOrder: 0,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
  }
}

const chapters = [
  chapter('c1', '第一章', 'f1'),
  chapter('c2', '第二章', 'f1'),
  chapter('c3', '未分组章', null),
]

function mountDialog(initialSelectedIds: string[] = ['c1']) {
  return mount(ChapterMergeExportDialog, {
    props: {
      open: true,
      workTitle: '作品A',
      chapters,
      folders: [folder],
      initialSelectedIds,
      saving: false,
      error: null,
    },
  })
}

function button(wrapper: ReturnType<typeof mountDialog>, label: string) {
  return wrapper.findAll('button').find((item) => item.text().includes(label))
}

describe('ChapterMergeExportDialog', () => {
  it('显示分卷分组与已选数量', () => {
    const wrapper = mountDialog()

    expect(wrapper.text()).toContain('第一卷')
    expect(wrapper.text()).toContain('未分组')
    expect(wrapper.text()).toContain('第一章')
    expect(wrapper.text()).toContain('已选 1 章')
  })

  it('全选与清空更新选中数量', async () => {
    const wrapper = mountDialog()

    await button(wrapper, '全选')!.trigger('click')
    expect(wrapper.text()).toContain('已选 3 章')

    await button(wrapper, '清空')!.trigger('click')
    expect(wrapper.text()).toContain('已选 0 章')
  })

  it('提交按章节顺序生成 ids', async () => {
    const wrapper = mountDialog(['c2', 'c1'])

    await button(wrapper, '开始导出')!.trigger('click')

    expect(wrapper.emitted('submit')?.[0]).toEqual([
      { ids: ['c1', 'c2'], format: 'txt', filename: '作品A-合并导出' },
    ])
  })

  it('切换格式后提交 Markdown', async () => {
    const wrapper = mountDialog()

    await button(wrapper, 'Markdown')!.trigger('click')
    await button(wrapper, '开始导出')!.trigger('click')

    expect(wrapper.emitted('submit')?.[0]?.[0]).toMatchObject({ format: 'md' })
  })

  it('点击分卷复选框切换整组', async () => {
    const wrapper = mountDialog([])
    const groupCheckbox = wrapper.findAll('input[type="checkbox"]')[0]

    await groupCheckbox.setValue(true)
    expect(wrapper.text()).toContain('已选 2 章')

    await groupCheckbox.setValue(false)
    expect(wrapper.text()).toContain('已选 0 章')
  })
})
