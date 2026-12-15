import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const { listOutlineDocuments, createDocument, deleteDocument } = vi.hoisted(() => ({
  listOutlineDocuments: vi.fn(),
  createDocument: vi.fn(),
  deleteDocument: vi.fn(),
}))

vi.mock('@/features/writer/services/documents', () => ({
  listOutlineDocuments,
  createDocument,
  deleteDocument,
}))

import WriterOutlinePanel from '@/features/writer/components/WriterOutlinePanel.vue'
import type { OutlineDocument } from '@/types/app'

function outline(overrides: Partial<OutlineDocument> = {}): OutlineDocument {
  return {
    id: 'o1',
    workId: 'work-1',
    title: '第一卷结构',
    category: 'work',
    wordCount: 120,
    sortOrder: 0,
    createdAt: '2026-12-10T10:00:00Z',
    updatedAt: '2026-12-10T15:05:00Z',
    ...overrides,
  }
}

async function mountPanel() {
  const wrapper = mount(WriterOutlinePanel, {
    attachTo: document.body,
    props: { workId: 'work-1', activeDocumentId: null },
  })

  await flushPromises()
  return wrapper
}

function chip(wrapper: ReturnType<typeof mount>, label: string) {
  const button = wrapper
    .findAll('button')
    .find((item) => item.text().replace(/\s+/g, '').startsWith(label))
  expect(button).toBeDefined()
  return button!
}

describe('WriterOutlinePanel 大纲面板', () => {
  beforeEach(() => {
    listOutlineDocuments.mockReset().mockResolvedValue([
      outline(),
      outline({ id: 'o2', title: '墨鱼设定', category: 'character', wordCount: 15 }),
      outline({ id: 'o3', title: '零散想法', category: 'idea', wordCount: 0 }),
    ])
    createDocument.mockReset().mockResolvedValue({
      id: 'new-outline',
      workId: 'work-1',
      folderId: null,
      title: '新大纲',
      wordCount: 0,
      revision: 0,
      sortOrder: 0,
      preview: '',
      createdAt: '2026-12-10T15:00:00Z',
      updatedAt: '2026-12-10T15:00:00Z',
      deletedAt: null,
      contentJson: { type: 'doc', content: [] },
      contentText: '',
    })
    deleteDocument.mockReset().mockResolvedValue(undefined)
  })

  afterEach(() => {
    document.body.innerHTML = ''
    vi.restoreAllMocks()
  })

  it('按分类筛选并显示分类与字数', async () => {
    const wrapper = await mountPanel()

    expect(wrapper.text()).toContain('第一卷结构')
    expect(wrapper.text()).toContain('墨鱼设定')
    expect(wrapper.text()).toContain('角色设定')
    expect(wrapper.text()).toContain('120 字')

    await chip(wrapper, '角色设定').trigger('click')

    expect(wrapper.text()).toContain('墨鱼设定')
    expect(wrapper.text()).not.toContain('第一卷结构')
    expect(wrapper.text()).not.toContain('零散想法')

    wrapper.unmount()
  })

  it('点击条目请求打开对应文档', async () => {
    const wrapper = await mountPanel()

    const item = wrapper.findAll('button').find((button) => button.text().includes('第一卷结构'))
    expect(item).toBeDefined()
    await item!.trigger('click')

    expect(wrapper.emitted('openDocument')).toEqual([['o1']])

    wrapper.unmount()
  })

  it('新增大纲带分类创建并直接打开', async () => {
    const wrapper = await mountPanel()

    ;(wrapper.vm as unknown as { openCreate: () => void }).openCreate()
    await flushPromises()

    const titleInput = wrapper.get('input[placeholder="例如：第一卷结构"]')
    await titleInput.setValue('第二卷结构')

    // 分类按钮在弹窗内，避免与列表顶部的筛选 chip 同名。
    const dialog = wrapper.get('[role="dialog"]')
    const volume = dialog
      .findAll('button')
      .find((button) => button.text().includes('分卷大纲'))
    expect(volume).toBeDefined()
    await volume!.trigger('click')
    await chip(wrapper, '创建并编辑').trigger('click')
    await flushPromises()

    expect(createDocument).toHaveBeenCalledWith({
      workId: 'work-1',
      title: '第二卷结构',
      outlineKind: 'volume',
    })
    expect(wrapper.emitted('openDocument')).toEqual([['new-outline']])

    wrapper.unmount()
  })

  it('右键菜单可以删除大纲', async () => {
    const wrapper = await mountPanel()
    vi.spyOn(window, 'confirm').mockReturnValue(true)

    const item = wrapper
      .findAll('button')
      .find((button) => button.text().includes('第一卷结构'))
    expect(item).toBeDefined()
    await item!.trigger('contextmenu')
    await flushPromises()

    const menu = Array.from(
      document.body.querySelectorAll<HTMLElement>('[role="menuitem"]'),
    ).find((entry) => entry.textContent?.trim() === '删除大纲')
    expect(menu).toBeDefined()
    menu!.dispatchEvent(new MouseEvent('click', { bubbles: true }))
    await flushPromises()

    expect(deleteDocument).toHaveBeenCalledWith('o1')
    expect(wrapper.emitted('deleted')).toEqual([['o1']])

    wrapper.unmount()
  })

  it('回收站入口请求外层打开统一浮层', async () => {
    const wrapper = await mountPanel()

    await wrapper.get('[aria-label="回收站"]').trigger('click')

    expect(wrapper.emitted('openTrash')).toHaveLength(1)

    wrapper.unmount()
  })
})
