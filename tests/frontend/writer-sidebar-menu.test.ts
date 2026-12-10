import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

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

function summary(id: string, title: string): DocumentSummary {
  return {
    id,
    workId: 'work-1',
    folderId: null,
    title,
    wordCount: 0,
    revision: 0,
    sortOrder: 0,
    preview: '',
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    deletedAt: null,
  }
}

const documents = [summary('doc-1', '第一章'), summary('doc-2', '第二章')]

function mountSidebar() {
  return mount(WriterSidebar, {
    attachTo: document.body,
    props: {
      folders: [],
      documents,
      activeFolder: 'all',
      activeDocumentId: null,
      loading: false,
      searchQuery: '',
      tab: 'chapters',
    },
  })
}

function menuItem(label: string): HTMLElement | undefined {
  return Array.from(document.body.querySelectorAll<HTMLElement>('[role="menuitem"]')).find(
    (item) => item.textContent?.trim() === label,
  )
}

describe('WriterSidebar 章节右键菜单', () => {
  beforeEach(() => {
    getSetting.mockReset()
    getSetting.mockReturnValue(null)
    setSetting.mockReset()
  })

  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('右键章节后可以导出该章节', async () => {
    const wrapper = mountSidebar()
    await wrapper
      .findAll('[data-document-id]')[0]!
      .trigger('contextmenu', { clientX: 20, clientY: 20 })

    expect(menuItem('打开')).toBeDefined()
    expect(menuItem('导出章节')).toBeDefined()
    expect(menuItem('重命名')).toBeDefined()
    expect(menuItem('合并导出章节')).toBeDefined()
    expect(menuItem('章节历史')).toBeDefined()
    expect(menuItem('删除章节')).toBeDefined()

    menuItem('导出章节')?.click()

    expect(wrapper.emitted('exportDocument')?.[0]).toEqual([documents[0]])
    wrapper.unmount()
  })

  it('右键章节后可以重命名和删除', async () => {
    const wrapper = mountSidebar()
    await wrapper
      .findAll('[data-document-id]')[1]!
      .trigger('contextmenu', { clientX: 20, clientY: 20 })
    menuItem('重命名')?.click()

    await wrapper
      .findAll('[data-document-id]')[0]!
      .trigger('contextmenu', { clientX: 20, clientY: 20 })
    menuItem('删除章节')?.click()

    expect(wrapper.emitted('renameDocument')?.[0]).toEqual([documents[1]])
    expect(wrapper.emitted('deleteDocument')?.[0]).toEqual([documents[0]])
    wrapper.unmount()
  })

  it('右键章节历史派发 historyDocument', async () => {
    const wrapper = mountSidebar()
    await wrapper.findAll('[data-document-id]')[1]!.trigger('contextmenu', {
      clientX: 20,
      clientY: 20,
    })

    menuItem('章节历史')?.click()

    expect(wrapper.emitted('historyDocument')?.[0]).toEqual([documents[1]])
    wrapper.unmount()
  })

  it('右键合并导出章节派发 mergeExportDocument', async () => {
    const wrapper = mountSidebar()
    await wrapper.findAll('[data-document-id]')[1]!.trigger('contextmenu', {
      clientX: 20,
      clientY: 20,
    })

    menuItem('合并导出章节')?.click()

    expect(wrapper.emitted('mergeExportDocument')?.[0]).toEqual([documents[1]])
    wrapper.unmount()
  })

  it('更多菜单的回收站入口请求外层打开浮层', async () => {
    const wrapper = mountSidebar()
    await wrapper.get('[aria-label="更多"]').trigger('click')
    const trash = Array.from(document.body.querySelectorAll('button')).find(
      (item) => item.textContent?.trim() === '回收站',
    )
    expect(trash).toBeDefined()
    trash!.click()

    expect(wrapper.emitted('openTrash')).toHaveLength(1)
    wrapper.unmount()
  })

  it('新建分卷使用浮层输入而不是原生 prompt', async () => {
    const prompt = vi.spyOn(window, 'prompt')
    const wrapper = mountSidebar()

    await wrapper.get('[aria-label="更多"]').trigger('click')
    const create = Array.from(document.body.querySelectorAll('button')).find(
      (item) => item.textContent?.trim() === '新建分卷',
    )
    expect(create).toBeDefined()

    create!.click()
    await flushPromises()

    expect(prompt).not.toHaveBeenCalled()
    const dialog = document.body.querySelector('[aria-label="新建分卷"]')
    expect(dialog).not.toBeNull()

    const input = dialog!.querySelector('input') as HTMLInputElement
    input.value = '第二卷'
    input.dispatchEvent(new Event('input'))
    await flushPromises()

    const confirm = Array.from(dialog!.querySelectorAll('button')).find(
      (item) => item.textContent?.trim() === '确定',
    )
    confirm!.click()
    await flushPromises()

    expect(wrapper.emitted('createFolder')?.[0]).toEqual(['第二卷', null])

    prompt.mockRestore()
    wrapper.unmount()
  })

  it('侧栏菜单提供导入与导出', async () => {
    const wrapper = mountSidebar()

    await wrapper.get('[aria-label="更多"]').trigger('click')
    const importItem = Array.from(document.body.querySelectorAll('button')).find(
      (item) => item.textContent?.trim() === '导入',
    )
    expect(importItem).toBeDefined()
    importItem!.click()
    expect(wrapper.emitted('importChapters')).toHaveLength(1)

    await wrapper.get('[aria-label="更多"]').trigger('click')
    const exportItem = Array.from(document.body.querySelectorAll('button')).find(
      (item) => item.textContent?.trim() === '导出',
    )
    expect(exportItem).toBeDefined()
    exportItem!.click()
    expect(wrapper.emitted('exportChapters')).toHaveLength(1)

    wrapper.unmount()
  })

  it('切换到角色标签时派发 update:tab', async () => {
    const wrapper = mountSidebar()
    const tab = wrapper
      .findAll('button')
      .find((item) => item.text().trim() === '角色')

    await tab!.trigger('click')

    expect(wrapper.emitted('update:tab')?.[0]).toEqual(['characters'])
    wrapper.unmount()
  })

  it('切换到大纲标签时派发 update:tab 并隐藏章节搜索', async () => {
    const wrapper = mount(WriterSidebar, {
      attachTo: document.body,
      props: {
        folders: [],
        documents,
        activeFolder: 'all',
        activeDocumentId: null,
        loading: false,
        searchQuery: '',
        tab: 'outline',
      },
      slots: { outline: '<div data-outline-slot />' },
    })

    expect(wrapper.find('[data-outline-slot]').exists()).toBe(true)
    expect(wrapper.find('[data-document-id]').exists()).toBe(false)
    expect(wrapper.find('input[type="search"]').exists()).toBe(false)

    // 头部「＋」改为新建大纲，不再新建章节。
    const create = wrapper.get('[aria-label="新建大纲"]')
    await create.trigger('click')

    expect(wrapper.emitted('createOutline')).toHaveLength(1)
    expect(wrapper.emitted('createDocument')).toBeUndefined()

    wrapper.unmount()
  })

  it('伏笔标签可切换，并用插槽渲染伏笔面板', async () => {
    const wrapper = mount(WriterSidebar, {
      attachTo: document.body,
      props: {
        folders: [],
        documents,
        activeFolder: 'all',
        activeDocumentId: null,
        loading: false,
        searchQuery: '',
        tab: 'foreshadows',
      },
      slots: { foreshadows: '<div data-foreshadow-slot />' },
    })

    expect(wrapper.find('[data-foreshadow-slot]').exists()).toBe(true)
    expect(wrapper.find('[data-document-id]').exists()).toBe(false)

    const create = wrapper.get('[aria-label="新建伏笔"]')
    await create.trigger('click')
    expect(wrapper.emitted('createForeshadow')).toHaveLength(1)

    const tabButton = wrapper
      .findAll('button')
      .find((item) => item.text().trim() === '伏笔' && !item.attributes('aria-label'))
    await tabButton!.trigger('click')
    expect(wrapper.emitted('update:tab')?.[0]).toEqual(['foreshadows'])

    wrapper.unmount()
  })

  it('角色标签用插槽替换章节列表并隐藏章节搜索', () => {
    const wrapper = mount(WriterSidebar, {
      attachTo: document.body,
      props: {
        folders: [],
        documents,
        activeFolder: 'all',
        activeDocumentId: null,
        loading: false,
        searchQuery: '',
        tab: 'characters',
      },
      slots: { characters: '<div data-character-slot />' },
    })

    expect(wrapper.find('[data-character-slot]').exists()).toBe(true)
    expect(wrapper.find('[data-document-id]').exists()).toBe(false)
    expect(wrapper.find('input[type="search"]').exists()).toBe(false)
    wrapper.unmount()
  })
})
