import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'

const { getSetting, setSetting } = vi.hoisted(() => ({
  getSetting: vi.fn<() => string | null>(() => null),
  setSetting: vi.fn(),
}))

vi.mock('@/services/settings', () => ({
  getSetting,
  setSetting,
  SettingsKeys: { writerSidebarFolds: 'ui.writer.sidebarFolds' },
}))

import WriterSidebar from '@/features/writer/components/WriterSidebar.vue'
import type { DocumentSummary } from '@/types/app'

function summary(id: string, sortOrder: number): DocumentSummary {
  return {
    id,
    workId: 'work-1',
    folderId: null,
    title: id,
    wordCount: 0,
    revision: 0,
    sortOrder,
    preview: '',
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    deletedAt: null,
  }
}

const documents = [summary('a', 0), summary('b', 1), summary('c', 2)]

function mountSidebar(showTrash = false) {
  return mount(WriterSidebar, {
    props: {
      folders: [],
      documents,
      activeFolder: 'all',
      showTrash,
      activeDocumentId: null,
      loading: false,
      searchQuery: '',
      tab: 'chapters',
    },
  })
}

function dataTransfer() {
  return { effectAllowed: '', dropEffect: '', setData: vi.fn() }
}

describe('WriterSidebar 拖拽排序', () => {
  beforeEach(() => {
    getSetting.mockReset()
    getSetting.mockReturnValue(null)
    setSetting.mockReset()
  })

  it('把章节拖到目标位置后按最新顺序派发事件', async () => {
    const wrapper = mountSidebar()
    const rows = wrapper.findAll('[data-document-id]')

    await rows[0].trigger('dragstart', { dataTransfer: dataTransfer() })
    await rows[2].trigger('dragover', { dataTransfer: dataTransfer() })
    await rows[2].trigger('drop')

    expect(wrapper.emitted('reorderDocuments')?.[0]).toEqual([['b', 'c', 'a']])
    expect(rows[0].attributes('draggable')).toBe('true')
  })

  it('回收站内禁用拖拽', async () => {
    const wrapper = mountSidebar(true)
    const rows = wrapper.findAll('[data-document-id]')

    await rows[0].trigger('dragstart', { dataTransfer: dataTransfer() })
    await rows[1].trigger('drop')

    expect(wrapper.emitted('reorderDocuments')).toBeUndefined()
    expect(rows[0].attributes('draggable')).toBe('false')
  })
})
