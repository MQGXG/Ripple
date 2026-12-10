import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const {
  listDocuments,
  purgeDocument,
  restoreDocument,
  listCharacters,
  listCharacterGroups,
  purgeCharacter,
  restoreCharacter,
  listDeletedForeshadows,
  purgeForeshadow,
  restoreForeshadow,
} = vi.hoisted(() => ({
  listDocuments: vi.fn(),
  purgeDocument: vi.fn(),
  restoreDocument: vi.fn(),
  listCharacters: vi.fn(),
  listCharacterGroups: vi.fn(),
  purgeCharacter: vi.fn(),
  restoreCharacter: vi.fn(),
  listDeletedForeshadows: vi.fn(),
  purgeForeshadow: vi.fn(),
  restoreForeshadow: vi.fn(),
}))

vi.mock('@/features/writer/services/documents', () => ({
  listDocuments,
  purgeDocument,
  restoreDocument,
}))

vi.mock('@/features/writer/services/characters', () => ({
  listCharacters,
  listCharacterGroups,
  purgeCharacter,
  restoreCharacter,
}))

vi.mock('@/features/writer/services/foreshadows', () => ({
  listDeletedForeshadows,
  purgeForeshadow,
  restoreForeshadow,
}))

import WriterTrashDialog from '@/features/writer/components/WriterTrashDialog.vue'
import type { CharacterSummary, DocumentSummary, Foreshadow } from '@/types/app'

function documentSummary(id: string, title: string, deletedAt: string): DocumentSummary {
  return {
    id,
    workId: 'work-1',
    folderId: null,
    title,
    wordCount: 30,
    revision: 0,
    sortOrder: 0,
    preview: '',
    createdAt: '2026-12-10T10:00:00Z',
    updatedAt: '2026-12-10T15:00:00Z',
    deletedAt,
  }
}

function characterSummary(id: string, name: string, groupId: string | null = null): CharacterSummary {
  return {
    id,
    workId: 'work-1',
    groupId,
    name,
    tagline: '',
    aliases: [],
    introPreview: '',
    profileDocumentId: null,
    color: '',
    sortOrder: 0,
    revision: 0,
    createdAt: '2026-12-10T10:00:00Z',
    updatedAt: '2026-12-10T15:00:00Z',
    deletedAt: '2026-12-10T16:00:00Z',
    tags: [],
  }
}

function foreshadow(id: string, title: string, status: Foreshadow['status']): Foreshadow {
  return {
    id,
    workId: 'work-1',
    title,
    description: '',
    status,
    plantedLocator: null,
    recoveredLocator: null,
    sortOrder: 0,
    revision: 0,
    createdAt: '2026-12-10T10:00:00Z',
    updatedAt: '2026-12-10T15:00:00Z',
    deletedAt: '2026-12-10T16:00:00Z',
  }
}

async function mountDialog(
  initialScope: 'chapter' | 'outline' | 'character' | 'foreshadow' = 'chapter',
) {
  const wrapper = mount(WriterTrashDialog, {
    attachTo: document.body,
    props: { open: true, workId: 'work-1', initialScope },
  })

  await flushPromises()
  return wrapper
}

function tab(wrapper: ReturnType<typeof mount>, label: string) {
  const button = wrapper.findAll('button').find((item) => item.text().startsWith(label))
  expect(button).toBeDefined()
  return button!
}

describe('WriterTrashDialog 统一回收站', () => {
  beforeEach(() => {
    listDocuments.mockReset().mockImplementation(async ({ scope }: { scope: string }) =>
      scope === 'chapter'
        ? [documentSummary('d1', '第一章', '2026-12-10T16:00:00Z')]
        : [documentSummary('d2', '第一卷结构', '2026-12-10T16:05:00Z')],
    )
    listCharacters.mockReset().mockResolvedValue([
      characterSummary('c1', '林砚', 'g1'),
      characterSummary('c2', '周野'),
    ])
    listCharacterGroups.mockReset().mockResolvedValue([
      {
        id: 'g1',
        workId: 'work-1',
        name: '主角',
        sortOrder: 0,
        createdAt: '2026-12-10T10:00:00Z',
        updatedAt: '2026-12-10T10:00:00Z',
      },
    ])
    purgeDocument.mockReset().mockResolvedValue(undefined)
    restoreDocument.mockReset().mockResolvedValue(undefined)
    purgeCharacter.mockReset().mockResolvedValue(undefined)
    restoreCharacter.mockReset().mockResolvedValue(undefined)
    listDeletedForeshadows.mockReset().mockResolvedValue([
      foreshadow('f1', '旧钥匙的来历', 'planted'),
    ])
    purgeForeshadow.mockReset().mockResolvedValue(undefined)
    restoreForeshadow.mockReset().mockResolvedValue(undefined)
  })

  afterEach(() => {
    document.body.innerHTML = ''
    vi.restoreAllMocks()
  })

  it('按章节 / 大纲 / 角色分区加载，并显示各类型计数', async () => {
    const wrapper = await mountDialog()

    expect(listDocuments).toHaveBeenCalledWith({
      workId: 'work-1',
      status: 'deleted',
      scope: 'chapter',
      limit: 500,
    })
    expect(listDocuments).toHaveBeenCalledWith({
      workId: 'work-1',
      status: 'deleted',
      scope: 'outline',
      limit: 500,
    })
    expect(listCharacters).toHaveBeenCalledWith('work-1', 'deleted')

    expect(wrapper.text()).toContain('第一章')
    expect(wrapper.text()).not.toContain('第一卷结构')

    await tab(wrapper, '大纲').trigger('click')
    expect(wrapper.text()).toContain('第一卷结构')
    expect(wrapper.text()).not.toContain('第一章')

    wrapper.unmount()
  })

  it('恢复章节后刷新列表并通知外层', async () => {
    const wrapper = await mountDialog()

    const restore = wrapper.findAll('button').find((item) => item.text() === '恢复')
    expect(restore).toBeDefined()
    await restore!.trigger('click')
    await flushPromises()

    expect(restoreDocument).toHaveBeenCalledWith('d1')
    expect(wrapper.emitted('changed')).toEqual([['chapter']])

    wrapper.unmount()
  })

  it('彻底删除前二次确认，确认后调用文档接口', async () => {
    vi.spyOn(window, 'confirm').mockReturnValue(true)
    const wrapper = await mountDialog()

    const purge = wrapper.findAll('button').find((item) => item.text() === '彻底删除')
    expect(purge).toBeDefined()
    await purge!.trigger('click')
    await flushPromises()

    expect(window.confirm).toHaveBeenCalled()
    expect(purgeDocument).toHaveBeenCalledWith('d1')
    expect(wrapper.emitted('changed')).toEqual([['chapter']])

    wrapper.unmount()
  })

  it('角色分区显示分组并调用角色恢复接口', async () => {
    const wrapper = await mountDialog('character')

    expect(wrapper.text()).toContain('林砚')
    expect(wrapper.text()).toContain('主角')
    expect(wrapper.text()).toContain('未分组')

    const restore = wrapper.findAll('button').find((item) => item.text() === '恢复')
    expect(restore).toBeDefined()
    await restore!.trigger('click')
    await flushPromises()

    expect(restoreCharacter).toHaveBeenCalledWith('c1')
    expect(wrapper.emitted('changed')).toEqual([['character']])

    wrapper.unmount()
  })

  it('伏笔分区显示状态并调用伏笔恢复接口', async () => {
    const wrapper = await mountDialog('foreshadow')

    expect(listDeletedForeshadows).toHaveBeenCalledWith('work-1')
    expect(wrapper.text()).toContain('旧钥匙的来历')
    expect(wrapper.text()).toContain('待回收')

    const restore = wrapper.findAll('button').find((item) => item.text() === '恢复')
    expect(restore).toBeDefined()
    await restore!.trigger('click')
    await flushPromises()

    expect(restoreForeshadow).toHaveBeenCalledWith('f1')
    expect(wrapper.emitted('changed')).toEqual([['foreshadow']])

    wrapper.unmount()
  })

  it('空分区显示对应空状态文案', async () => {
    listDocuments.mockResolvedValue([])
    listDeletedForeshadows.mockResolvedValue([])
    const wrapper = await mountDialog('outline')

    expect(wrapper.text()).toContain('大纲回收站为空。')

    wrapper.unmount()
  })
})
