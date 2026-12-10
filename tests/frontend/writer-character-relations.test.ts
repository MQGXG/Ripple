import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const {
  listCharacterRelations,
  createCharacterRelation,
  updateCharacterRelation,
  deleteCharacterRelation,
} = vi.hoisted(() => ({
  listCharacterRelations: vi.fn(),
  createCharacterRelation: vi.fn(),
  updateCharacterRelation: vi.fn(),
  deleteCharacterRelation: vi.fn(),
}))

vi.mock('@/features/writer/services/characters', () => ({
  listCharacterRelations,
  createCharacterRelation,
  updateCharacterRelation,
  deleteCharacterRelation,
}))

import WriterCharacterRelationsDialog from '@/features/writer/components/WriterCharacterRelationsDialog.vue'
import type { CharacterRelation, CharacterSummary } from '@/types/app'

function character(id: string, name: string): CharacterSummary {
  return {
    id,
    workId: 'work-1',
    groupId: null,
    name,
    tagline: '',
    aliases: [],
    introPreview: '',
    profileDocumentId: null,
    color: '',
    sortOrder: 0,
    revision: 0,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    deletedAt: null,
    tags: [],
  }
}

function relation(overrides: Partial<CharacterRelation> = {}): CharacterRelation {
  return {
    id: 'r1',
    workId: 'work-1',
    fromCharacterId: 'c1',
    toCharacterId: 'c2',
    fromName: '墨鱼',
    toName: '熊铁',
    fromLabel: '师傅',
    toLabel: '徒弟',
    description: '',
    sortOrder: 0,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    ...overrides,
  }
}

const characters = [character('c1', '墨鱼'), character('c2', '熊铁')]

async function mountDialog(focusCharacterId: string | null = null) {
  const wrapper = mount(WriterCharacterRelationsDialog, {
    attachTo: document.body,
    props: {
      open: true,
      workId: 'work-1',
      characters,
      focusCharacterId,
    },
  })

  await flushPromises()
  return wrapper
}

function buttonByText(wrapper: ReturnType<typeof mount>, text: string) {
  const button = wrapper.findAll('button').find((item) => item.text().trim() === text)
  expect(button).toBeDefined()
  return button!
}

describe('WriterCharacterRelationsDialog 角色关系图', () => {
  beforeEach(() => {
    listCharacterRelations.mockReset().mockResolvedValue([])
    createCharacterRelation.mockReset().mockImplementation(async (draft) =>
      relation({
        fromCharacterId: draft.fromCharacterId,
        toCharacterId: draft.toCharacterId,
        fromLabel: draft.fromLabel,
        toLabel: draft.toLabel,
      }),
    )
    updateCharacterRelation.mockReset().mockImplementation(async (draft) =>
      relation({ fromLabel: draft.fromLabel, toLabel: draft.toLabel }),
    )
    deleteCharacterRelation.mockReset().mockResolvedValue(undefined)
    vi.spyOn(window, 'confirm').mockReturnValue(true)
  })

  afterEach(() => {
    document.body.innerHTML = ''
    vi.restoreAllMocks()
  })

  it('新建关系预选两个角色，称谓为空时不能保存', async () => {
    const wrapper = await mountDialog()
    await buttonByText(wrapper, '＋ 新建关系').trigger('click')
    await flushPromises()

    const selects = wrapper.findAll('select')
    expect(selects).toHaveLength(2)
    expect((selects[0].element as HTMLSelectElement).value).toBe('c1')
    expect((selects[1].element as HTMLSelectElement).value).toBe('c2')

    const save = buttonByText(wrapper, '保存关系')
    expect(save.attributes('disabled')).toBeDefined()

    await wrapper.get('input[placeholder="例如：师傅"]').setValue('师傅')
    expect(save.attributes('disabled')).toBeUndefined()

    await save.trigger('click')
    await flushPromises()

    expect(createCharacterRelation).toHaveBeenCalledWith(
      expect.objectContaining({
        workId: 'work-1',
        fromCharacterId: 'c1',
        toCharacterId: 'c2',
        fromLabel: '师傅',
        toLabel: '',
      }),
    )

    wrapper.unmount()
  })

  it('关系卡片展示双向称谓与描述', async () => {
    listCharacterRelations.mockResolvedValue([relation({ description: '亦师亦友' })])

    const wrapper = await mountDialog('c1')

    expect(wrapper.text()).toContain('角色关系（1）')
    expect(wrapper.text()).toContain('墨鱼 → 熊铁：师傅')
    expect(wrapper.text()).toContain('熊铁 → 墨鱼：徒弟')
    expect(wrapper.text()).toContain('亦师亦友')
    expect(buttonByText(wrapper, '编辑')).toBeDefined()
    expect(buttonByText(wrapper, '删除')).toBeDefined()

    wrapper.unmount()
  })

  it('编辑关系可以只保留反向称谓', async () => {
    listCharacterRelations.mockResolvedValue([relation()])

    const wrapper = await mountDialog('c1')
    await buttonByText(wrapper, '编辑').trigger('click')
    await flushPromises()

    await wrapper.get('input[placeholder="例如：师傅"]').setValue('')
    await buttonByText(wrapper, '保存').trigger('click')
    await flushPromises()

    expect(updateCharacterRelation).toHaveBeenCalledWith(
      expect.objectContaining({ id: 'r1', fromLabel: '', toLabel: '徒弟' }),
    )

    wrapper.unmount()
  })

  it('图上称谓靠近被称呼的一方', async () => {
    listCharacterRelations.mockResolvedValue([relation()])

    const wrapper = await mountDialog()
    const svg = wrapper.get('svg')

    const circles = Array.from(svg.element.querySelectorAll('circle')).map((circle) => ({
      x: Number(circle.getAttribute('cx')),
      y: Number(circle.getAttribute('cy')),
    }))
    expect(circles).toHaveLength(2)

    // characters 顺序固定为 [墨鱼, 熊铁]，节点按同一顺序布局。
    const [moyu, xiongtie] = circles

    const labelPosition = (text: string) => {
      const element = Array.from(svg.element.querySelectorAll('text')).find(
        (item) => item.textContent?.trim() === text,
      )
      expect(element).toBeDefined()
      return {
        x: Number(element!.getAttribute('x')),
        y: Number(element!.getAttribute('y')),
      }
    }

    const master = labelPosition('师傅')
    const apprentice = labelPosition('徒弟')

    const distance = (a: { x: number; y: number }, b: { x: number; y: number }) =>
      Math.hypot(a.x - b.x, a.y - b.y)

    // 「墨鱼 称 熊铁 为师傅」：师傅应靠近熊铁；徒弟应靠近墨鱼。
    expect(distance(master, xiongtie)).toBeLessThan(distance(master, moyu))
    expect(distance(apprentice, moyu)).toBeLessThan(distance(apprentice, xiongtie))

    wrapper.unmount()
  })
})
