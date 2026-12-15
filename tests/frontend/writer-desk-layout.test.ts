import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'

const { listWriterWorks, listWriterWorkGroups, routerPush, reorderWriterDesk } = vi.hoisted(
  () => ({
    listWriterWorks: vi.fn(),
    listWriterWorkGroups: vi.fn(),
    routerPush: vi.fn(),
    reorderWriterDesk: vi.fn(async () => {}),
  }),
)

vi.mock('vue-router', () => ({
  useRouter: () => ({ push: routerPush }),
}))

vi.mock('@/composables/useNotice', () => ({
  notify: { success: vi.fn(), error: vi.fn() },
}))

vi.mock('@/platform/dialog', () => ({ open: vi.fn() }))
vi.mock('@/platform/dragDrop', () => ({
  onFileDrop: vi.fn(async () => () => {}),
}))

vi.mock('@/features/writer/services/writerWorks', () => ({
  clearWriterWorkCover: vi.fn(),
  createWriterWork: vi.fn(),
  deleteWriterWork: vi.fn(),
  listWriterWorks,
  moveWriterWorkToGroup: vi.fn(),
  purgeWriterWork: vi.fn(),
  restoreWriterWork: vi.fn(),
  setWriterWorkCover: vi.fn(),
  setWriterWorkHidden: vi.fn(),
  updateWriterWork: vi.fn(),
  reorderWriterDesk,
}))

vi.mock('@/features/writer/services/writerWorkGroups', () => ({
  createWriterWorkGroup: vi.fn(),
  deleteWriterWorkGroup: vi.fn(),
  listWriterWorkGroups,
  renameWriterWorkGroup: vi.fn(),
  setWriterWorkGroupHidden: vi.fn(),
}))

vi.mock('@/features/writer/services/batch', () => ({
  runBatchSequential: vi.fn(async () => 0),
}))

vi.mock('@/features/writer/services/writerImportBatch', () => ({
  importWriterBook: vi.fn(),
}))

vi.mock('@/features/writer/services/writerImport', () => ({
  WriterImportCancelledError: class WriterImportCancelledError extends Error {},
}))

vi.mock('@/features/writer/services/workExport', () => ({
  exportWriterWork: vi.fn(),
  exportWriterWorkDocx: vi.fn(),
  exportWriterWorkEpub: vi.fn(),
  exportWriterWorkFolder: vi.fn(),
}))

import WriterDeskPage from '@/features/writer/pages/WriterDeskPage.vue'
import WriterSortPage from '@/features/writer/pages/WriterSortPage.vue'
import WriterWorkRow from '@/features/writer/components/WriterWorkRow.vue'
import WriterWorkGroupPicker from '@/features/writer/components/WriterWorkGroupPicker.vue'
import type { WriterWork, WriterWorkGroup } from '@/types/app'

function work(overrides: Partial<WriterWork>): WriterWork {
  return {
    id: 'work-1',
    title: '作品一',
    author: '作者',
    description: null,
    coverPath: null,
    groupId: null,
    sortOrder: 0,
    hiddenAt: null,
    volumeCount: 1,
    chapterCount: 2,
    wordCount: 1000,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-02T00:00:00Z',
    deletedAt: null,
    ...overrides,
  }
}

function group(overrides: Partial<WriterWorkGroup>): WriterWorkGroup {
  return {
    id: 'g1',
    name: '长篇',
    sortOrder: 0,
    hiddenAt: null,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    ...overrides,
  }
}

const groups = [
  group({ id: 'g1', name: '长篇' }),
  group({ id: 'g2', name: '短篇', hiddenAt: '2026-01-02T00:00:00Z' }),
]
const works = [
  work({ id: 'w1', title: '长篇小说', groupId: 'g1' }),
  work({ id: 'w2', title: '短篇集', groupId: 'g2' }),
  work({ id: 'w3', title: '随笔', updatedAt: '2026-01-05T00:00:00Z' }),
  work({ id: 'w4', title: '隐藏作品', groupId: 'g1', hiddenAt: '2026-01-02T00:00:00Z' }),
]

function mountDesk() {
  return mount(WriterDeskPage, {
    attachTo: document.body,
    global: {
      stubs: {
        WriterDeskTabs: true,
        WriterWorkDialog: true,
        WriterWorkGroupDialog: true,
        WriterWorkExportDialog: true,
        WriterImportOverlay: true,
        WriterWorkGroupPicker: true,
        WriterWorkCard: {
          props: ['work'],
          template: '<div data-work-card :data-id="work.id">{{ work.title }}</div>',
        },
        WriterWorkRow: {
          props: ['work'],
          template: '<div data-work-row :data-id="work.id">{{ work.title }}</div>',
        },
      },
    },
  })
}

describe('码字台分组与视图切换', () => {
  beforeEach(() => {
    window.localStorage.clear()
    document.body.innerHTML = ''
    routerPush.mockReset()
    listWriterWorks.mockReset().mockImplementation(async (deleted: boolean) =>
      deleted ? [] : works,
    )
    listWriterWorkGroups.mockReset().mockResolvedValue(groups)
  })

  it('分组改为顶部分类栏，隐藏分组同时隐藏其作品', async () => {
    const wrapper = mountDesk()
    await flushPromises()

    const bar = wrapper.get('[data-writer-groups]')
    expect(bar.text()).toContain('全部')
    expect(bar.text()).toContain('未分组')
    expect(bar.find('[data-group-id="g1"]').exists()).toBe(true)
    expect(bar.find('[data-group-id="g2"]').exists()).toBe(false)
    expect(bar.text()).toContain('新建分组')

    const cards = wrapper.findAll('[data-work-card]')
    expect(cards.map((card) => card.attributes('data-id'))).toEqual(['w1', 'w3'])
    wrapper.unmount()
  })

  it('未分组与分组筛选可直接切换，不需要退回再进', async () => {
    const wrapper = mountDesk()
    await flushPromises()

    const ungrouped = wrapper
      .findAll('[data-writer-groups] button')
      .find((button) => button.text().startsWith('未分组'))!
    await ungrouped.trigger('click')
    expect(wrapper.findAll('[data-work-card]').map((card) => card.attributes('data-id'))).toEqual([
      'w3',
    ])

    await wrapper.get('[data-group-id="g1"] > button').trigger('click')
    expect(wrapper.findAll('[data-work-card]').map((card) => card.attributes('data-id'))).toEqual([
      'w1',
    ])
    wrapper.unmount()
  })

  it('网格 / 列表视图可切换并记忆选择', async () => {
    const wrapper = mountDesk()
    await flushPromises()

    expect(wrapper.findAll('[data-work-card]')).toHaveLength(2)
    expect(wrapper.findAll('[data-work-row]')).toHaveLength(0)

    await wrapper.get('[aria-label="列表视图"]').trigger('click')

    expect(wrapper.findAll('[data-work-card]')).toHaveLength(0)
    expect(wrapper.findAll('[data-work-row]').map((row) => row.attributes('data-id'))).toEqual([
      'w1',
      'w3',
    ])
    expect(window.localStorage.getItem('ripple.writer.desk.layout')).toBe('list')
    wrapper.unmount()

    const remounted = mountDesk()
    await flushPromises()
    expect(remounted.findAll('[data-work-row]').map((row) => row.attributes('data-id'))).toEqual([
      'w1',
      'w3',
    ])
    remounted.unmount()
  })

  it('列表视图下按最近更新排序会立即重排', async () => {
    const wrapper = mountDesk()
    await flushPromises()
    await wrapper.get('[aria-label="列表视图"]').trigger('click')

    await wrapper.get('select[title="作品排序"]').setValue('updated')
    expect(wrapper.findAll('[data-work-row]').map((row) => row.attributes('data-id'))).toEqual([
      'w3',
      'w1',
    ])
    wrapper.unmount()
  })

  it('列表视图下点击写作入口可以进入作品', async () => {
    window.localStorage.setItem('ripple.writer.desk.layout', 'list')
    const wrapper = mount(WriterDeskPage, {
      attachTo: document.body,
      global: {
        stubs: {
          WriterDeskTabs: true,
          WriterWorkDialog: true,
          WriterWorkGroupDialog: true,
          WriterWorkExportDialog: true,
          WriterImportOverlay: true,
          WriterWorkGroupPicker: true,
          WriterWorkCard: true,
        },
      },
    })
    await flushPromises()

    const writeButton = wrapper.findAll('button').find((button) => button.text() === '写作')!
    await writeButton.trigger('click')
    expect(routerPush).toHaveBeenCalledWith({
      name: 'writer-work',
      params: { workId: 'w1' },
    })
    wrapper.unmount()
  })

  it('作品回收站有可见的返回入口，并保持当前视图', async () => {
    const wrapper = mountDesk()
    await flushPromises()
    await wrapper.get('[aria-label="列表视图"]').trigger('click')

    await wrapper
      .findAll('button')
      .find((button) => button.text().includes('更多操作'))!
      .trigger('click')
    await wrapper.findAll('button').find((button) => button.text().includes('作品回收站'))!.trigger('click')
    await flushPromises()

    const trashHeader = wrapper.get('[data-writer-trash-header]')
    expect(trashHeader.text()).toContain('作品回收站')
    const back = trashHeader.findAll('button').find((button) => button.text().includes('返回码字台'))!
    await back.trigger('click')

    expect(wrapper.find('[data-writer-groups]').exists()).toBe(true)
    expect(wrapper.findAll('[data-work-row]')).toHaveLength(2)
    wrapper.unmount()
  })

  it('作品排序页沿用列表视图并可切回网格', async () => {
    window.localStorage.setItem('ripple.writer.desk.layout', 'list')
    const wrapper = mount(WriterSortPage, { attachTo: document.body })
    await flushPromises()

    expect(wrapper.findAll('[data-sort-row]')).toHaveLength(6)
    expect(wrapper.find('.cover-grid').exists()).toBe(false)

    await wrapper.get('[aria-label="网格视图"]').trigger('click')
    expect(wrapper.find('.cover-grid').exists()).toBe(true)
    expect(wrapper.find('[data-sort-list]').exists()).toBe(false)
    expect(window.localStorage.getItem('ripple.writer.desk.layout')).toBe('grid')
    wrapper.unmount()
  })

  it('作品排序页列表行支持指针拖拽并保存新顺序', async () => {
    window.localStorage.setItem('ripple.writer.desk.layout', 'list')
    reorderWriterDesk.mockClear()
    const wrapper = mount(WriterSortPage, { attachTo: document.body })
    await flushPromises()

    const rows = wrapper.findAll('[data-sort-row]')
    const originalIds = rows.map((row) => row.attributes('data-drag-sort-id'))
    Object.defineProperty(document, 'elementFromPoint', {
      configurable: true,
      value: vi.fn(() => rows[2]!.element),
    })

    rows[0]!.element.dispatchEvent(
      new MouseEvent('pointerdown', { bubbles: true, button: 0, clientX: 10, clientY: 10 }),
    )
    window.dispatchEvent(new MouseEvent('pointermove', { bubbles: true, clientX: 30, clientY: 30 }))
    window.dispatchEvent(new MouseEvent('pointerup', { bubbles: true }))
    await flushPromises()

    expect(reorderWriterDesk).toHaveBeenCalledTimes(1)
    const ordered = (
      reorderWriterDesk.mock.calls[0] as unknown as [Array<{ kind: string; id: string }>]
    )[0].map((item) => `${item.kind}:${item.id}`)
    const expected = [...originalIds]
    const [moved] = expected.splice(0, 1)
    expected.splice(originalIds.indexOf(originalIds[2]!), 0, moved!)
    expect(ordered).toEqual(expected)
    delete (document as unknown as { elementFromPoint?: unknown }).elementFromPoint
    wrapper.unmount()
  })

  it('显示隐藏后隐藏分组及其作品一并出现', async () => {
    const wrapper = mountDesk()
    await flushPromises()

    await wrapper.findAll('button').find((button) => button.text().includes('更多操作'))!.trigger('click')
    const showHidden = wrapper.findAll('button').find((button) => button.text().includes('显示隐藏'))!
    await showHidden.trigger('click')
    await flushPromises()

    expect(wrapper.get('[data-group-id="g2"]').text()).toContain('隐藏')
    expect(wrapper.findAll('[data-work-card]').map((card) => card.attributes('data-id'))).toEqual([
      'w1',
      'w2',
      'w3',
      'w4',
    ])
    wrapper.unmount()
  })
})

describe('WriterWorkRow / WriterWorkGroupPicker', () => {
  beforeEach(() => {
    document.body.innerHTML = ''
  })

  it('列表行支持进入写作、批量选择和回收站操作', async () => {
    const item = work({ id: 'w1', title: '长篇小说' })
    const wrapper = mount(WriterWorkRow, {
      attachTo: document.body,
      props: { work: item, groupName: '长篇', selectMode: false, selected: false },
    })

    const titleButton = wrapper
      .findAll('button')
      .find((button) => button.text().includes('长篇小说'))!
    await titleButton.trigger('click')
    expect(wrapper.emitted('open')?.at(-1)).toEqual(['w1'])

    await wrapper.setProps({ selectMode: true })
    await titleButton.trigger('click')
    expect(wrapper.emitted('toggleSelect')?.at(-1)).toEqual(['w1'])
    wrapper.unmount()

    const deleted = mount(WriterWorkRow, {
      attachTo: document.body,
      props: { work: item, deleted: true },
    })
    const buttons = deleted.findAll('button')
    await buttons.find((button) => button.text() === '恢复')!.trigger('click')
    await buttons.find((button) => button.text() === '彻底删除')!.trigger('click')
    expect(deleted.emitted('restore')?.at(-1)).toEqual(['w1'])
    expect(deleted.emitted('purge')?.at(-1)).toEqual([item])
    deleted.unmount()
  })

  it('分组选择弹窗显示数量并支持搜索', async () => {
    const wrapper = mount(WriterWorkGroupPicker, {
      attachTo: document.body,
      props: {
        open: true,
        groups: [group({ id: 'g1', name: '长篇' }), group({ id: 'g2', name: '短篇' })],
        counts: { g1: 2, g2: 1 },
        ungroupedCount: 3,
        currentGroupId: 'g1',
      },
    })

    expect(wrapper.text()).toContain('2 部')
    expect(wrapper.text()).toContain('3 部')

    await wrapper.get('input[aria-label="搜索分组"]').setValue('短')
    const groupButtons = wrapper.findAll('button').filter((button) => button.text().includes('部'))
    expect(groupButtons.some((button) => button.text().includes('短篇'))).toBe(true)
    expect(groupButtons.some((button) => button.text().includes('长篇'))).toBe(false)

    await wrapper.findAll('button').find((button) => button.text().includes('短篇'))!.trigger('click')
    expect(wrapper.emitted('pick')?.at(-1)).toEqual(['g2'])
    wrapper.unmount()
  })
})
