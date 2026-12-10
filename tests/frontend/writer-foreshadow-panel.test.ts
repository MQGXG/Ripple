import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const { listForeshadows, createForeshadow, updateForeshadow, deleteForeshadow } = vi.hoisted(
  () => ({
    listForeshadows: vi.fn(),
    createForeshadow: vi.fn(),
    updateForeshadow: vi.fn(),
    deleteForeshadow: vi.fn(),
  }),
)

vi.mock('@/features/writer/services/foreshadows', () => ({
  listForeshadows,
  createForeshadow,
  updateForeshadow,
  deleteForeshadow,
}))

import WriterForeshadowPanel from '@/features/writer/components/WriterForeshadowPanel.vue'
import type { Foreshadow, ForeshadowLocator } from '@/types/app'

function locator(text: string): ForeshadowLocator {
  return {
    documentId: 'doc-1',
    documentTitle: '第一章',
    from: 3,
    to: 3 + text.length,
    text,
  }
}

function foreshadow(
  id: string,
  title: string,
  status: Foreshadow['status'] = 'planted',
  planted: ForeshadowLocator | null = null,
): Foreshadow {
  return {
    id,
    workId: 'work-1',
    title,
    description: `${title}的说明`,
    status,
    plantedLocator: planted,
    recoveredLocator: null,
    sortOrder: 0,
    revision: 0,
    createdAt: '2026-12-10T10:00:00Z',
    updatedAt: '2026-12-10T15:00:00Z',
    deletedAt: null,
  }
}

function mountPanel(captureLocator?: () => ForeshadowLocator | null) {
  return mount(WriterForeshadowPanel, {
    attachTo: document.body,
    props: { workId: 'work-1', captureLocator },
  })
}

describe('WriterForeshadowPanel 伏笔面板', () => {
  beforeEach(() => {
    listForeshadows.mockReset().mockResolvedValue([
      foreshadow('f1', '旧钥匙', 'planted', locator('一把旧钥匙')),
      foreshadow('f2', '无名信', 'unplanted'),
      foreshadow('f3', '钟声', 'recovered'),
    ])
    createForeshadow.mockReset().mockImplementation(async (draft: unknown) => ({
      ...foreshadow('f4', '新伏笔', 'unplanted'),
      ...(draft as object),
    }))
    updateForeshadow.mockReset().mockImplementation(async (draft: { id: string }) => ({
      ...foreshadow(draft.id, '已回收的伏笔', 'recovered'),
    }))
    deleteForeshadow.mockReset().mockResolvedValue(undefined)
  })

  afterEach(() => {
    vi.restoreAllMocks()
  })

  it('加载列表并按状态筛选，显示各状态数量', async () => {
    const wrapper = mountPanel()
    await flushPromises()

    expect(listForeshadows).toHaveBeenCalledWith('work-1')
    expect(wrapper.text()).toContain('旧钥匙')
    expect(wrapper.text()).toContain('无名信')

    const recoveredFilter = wrapper
      .findAll('button')
      .find((item) => item.text().startsWith('已回收'))
    await recoveredFilter!.trigger('click')

    expect(wrapper.text()).toContain('钟声')
    expect(wrapper.text()).not.toContain('无名信')

    wrapper.unmount()
  })

  it('新建伏笔时提交当前作品与表单内容', async () => {
    const wrapper = mountPanel()
    await flushPromises()

    await wrapper.get('[aria-label="新建伏笔"]').trigger('click')

    const title = wrapper.get('input[type="text"]')
    await title.setValue('新伏笔')

    const save = wrapper.findAll('button').find((item) => item.text() === '保存')
    await save!.trigger('click')
    await flushPromises()

    expect(createForeshadow).toHaveBeenCalledWith(
      expect.objectContaining({ workId: 'work-1', title: '新伏笔', status: 'unplanted' }),
    )
    expect(wrapper.emitted('changed')).toHaveLength(1)

    wrapper.unmount()
  })

  it('埋下位置可定位到正文原文', async () => {
    const wrapper = mountPanel()
    await flushPromises()

    const locate = wrapper
      .findAll('button')
      .find((item) => item.text().startsWith('埋下 ·'))
    await locate!.trigger('click')

    expect(wrapper.emitted('locate')?.[0]).toEqual([locator('一把旧钥匙')])

    wrapper.unmount()
  })

  it('「标记回收」以已回收状态提交更新', async () => {
    const wrapper = mountPanel()
    await flushPromises()

    const mark = wrapper.findAll('button').find((item) => item.text() === '标记回收')
    await mark!.trigger('click')
    await flushPromises()

    const save = wrapper.findAll('button').find((item) => item.text() === '保存')
    await save!.trigger('click')
    await flushPromises()

    expect(updateForeshadow).toHaveBeenCalledWith(
      expect.objectContaining({ id: 'f1', status: 'recovered' }),
    )

    wrapper.unmount()
  })

  it('删除伏笔前确认并调用删除接口', async () => {
    vi.spyOn(window, 'confirm').mockReturnValue(true)
    const wrapper = mountPanel()
    await flushPromises()

    const remove = wrapper.findAll('button').find((item) => item.text() === '删除')
    await remove!.trigger('click')
    await flushPromises()

    expect(deleteForeshadow).toHaveBeenCalledWith('f1')
    wrapper.unmount()
  })

  it('正文右键带入埋下位置时新建默认待回收', async () => {
    const wrapper = mountPanel(() => locator('当前选区'))
    await flushPromises()

    const panel = wrapper.vm as unknown as {
      openCreate: (value?: ForeshadowLocator | null) => void
    }
    panel.openCreate(locator('当前选区'))
    await flushPromises()

    expect(wrapper.text()).toContain('当前选区')

    const title = wrapper.get('input[type="text"]')
    await title.setValue('右键伏笔')

    const save = wrapper.findAll('button').find((item) => item.text() === '保存')
    await save!.trigger('click')
    await flushPromises()

    expect(createForeshadow).toHaveBeenCalledWith(
      expect.objectContaining({
        title: '右键伏笔',
        status: 'planted',
        plantedLocator: locator('当前选区'),
      }),
    )

    wrapper.unmount()
  })

  it('使用当前选区按钮读取编辑器选区', async () => {
    const wrapper = mountPanel(() => locator('实时选区'))
    await flushPromises()

    await wrapper.get('[aria-label="新建伏笔"]').trigger('click')

    const useSelection = wrapper
      .findAll('button')
      .filter((item) => item.text() === '使用当前选区')[0]
    await useSelection!.trigger('click')

    expect(wrapper.text()).toContain('实时选区')

    wrapper.unmount()
  })

  it('打开回收站按钮派发事件', async () => {
    const wrapper = mountPanel()
    await flushPromises()

    const trash = wrapper.findAll('button').find((item) => item.text() === '回收站')
    await trash!.trigger('click')

    expect(wrapper.emitted('openTrash')).toHaveLength(1)
    wrapper.unmount()
  })
})
