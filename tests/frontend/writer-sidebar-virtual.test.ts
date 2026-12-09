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

function summary(index: number): DocumentSummary {
  return {
    id: `doc-${index}`,
    workId: 'work-1',
    folderId: null,
    title: `第 ${index} 章`,
    wordCount: index,
    revision: 0,
    sortOrder: index,
    preview: '',
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    deletedAt: null,
  }
}

const documents = Array.from({ length: 100 }, (_, index) => summary(index))

function mountSidebar(searchQuery = '') {
  return mount(WriterSidebar, {
    attachTo: document.body,
    props: {
      folders: [],
      documents,
      activeFolder: 'all',
      showTrash: false,
      activeDocumentId: null,
      loading: false,
      searchQuery,
      tab: 'chapters',
    },
  })
}

describe('WriterSidebar 长目录', () => {
  beforeEach(() => {
    getSetting.mockReset()
    getSetting.mockReturnValue(null)
    setSetting.mockReset()
  })

  it('100 章时只渲染视口附近的章节', async () => {
    const wrapper = mountSidebar()
    await wrapper.vm.$nextTick()

    const rendered = wrapper.findAll('[data-document-id]')
    expect(rendered.length).toBeGreaterThan(0)
    expect(rendered.length).toBeLessThan(documents.length)
    expect(rendered[0]?.attributes('data-document-id')).toBe('doc-0')
  })

  it('滚动后渲染靠后的章节', async () => {
    const wrapper = mountSidebar()
    await wrapper.vm.$nextTick()

    const viewport = wrapper.findAll('.overflow-y-auto').at(-1)!.element as HTMLElement
    viewport.scrollTop = 2800
    viewport.dispatchEvent(new Event('scroll'))
    await wrapper.vm.$nextTick()

    const rendered = wrapper.findAll('[data-document-id]')
    const ids = rendered.map((row) => row.attributes('data-document-id'))
    expect(ids).toContain('doc-50')
    expect(ids).not.toContain('doc-0')
  })

  it('搜索输入派发 update:searchQuery', async () => {
    const wrapper = mountSidebar()

    await wrapper.get('input[type="search"]').setValue('第一章')

    expect(wrapper.emitted('update:searchQuery')?.[0]).toEqual(['第一章'])
  })
})
