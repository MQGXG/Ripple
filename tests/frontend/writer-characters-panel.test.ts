import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent, h, onMounted } from 'vue'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const {
  listCharacterGroups,
  listCharacters,
  getCharacter,
  createCharacter,
  updateCharacter,
  deleteCharacter,
  restoreCharacter,
  purgeCharacter,
  createCharacterGroup,
  renameCharacterGroup,
  deleteCharacterGroup,
  reorderCharacterGroups,
  reorderCharacters,
  listCharacterAppearances,
  scanCharacterAppearances,
  listCharacterRelations,
  createCharacterRelation,
  updateCharacterRelation,
  deleteCharacterRelation,
} = vi.hoisted(() => ({
  listCharacterGroups: vi.fn(),
  listCharacters: vi.fn(),
  getCharacter: vi.fn(),
  createCharacter: vi.fn(),
  updateCharacter: vi.fn(),
  deleteCharacter: vi.fn(),
  restoreCharacter: vi.fn(),
  purgeCharacter: vi.fn(),
  createCharacterGroup: vi.fn(),
  renameCharacterGroup: vi.fn(),
  deleteCharacterGroup: vi.fn(),
  reorderCharacterGroups: vi.fn(),
  reorderCharacters: vi.fn(),
  listCharacterAppearances: vi.fn(),
  scanCharacterAppearances: vi.fn(),
  listCharacterRelations: vi.fn(),
  createCharacterRelation: vi.fn(),
  updateCharacterRelation: vi.fn(),
  deleteCharacterRelation: vi.fn(),
}))

vi.mock('@/features/writer/services/characters', () => ({
  listCharacterGroups,
  listCharacters,
  getCharacter,
  createCharacter,
  updateCharacter,
  deleteCharacter,
  restoreCharacter,
  purgeCharacter,
  createCharacterGroup,
  renameCharacterGroup,
  deleteCharacterGroup,
  reorderCharacterGroups,
  reorderCharacters,
  listCharacterAppearances,
  scanCharacterAppearances,
  listCharacterRelations,
  createCharacterRelation,
  updateCharacterRelation,
  deleteCharacterRelation,
}))

vi.mock('@/features/writer/services/documents', () => ({
  listDocumentTree: vi.fn(async () => []),
  createDocument: vi.fn(),
}))

import WriterCharacterPanel from '@/features/writer/components/WriterCharacterPanel.vue'

const editorAdapter = {
  getJSON: () => ({ type: 'doc', content: [] }),
  getText: () => '',
  canUndo: () => false,
  canRedo: () => false,
  isActive: () => false,
  getLinkHref: () => null,
  getImageWidth: () => null,
  getImageAlign: () => 'center',
}

const WriterEditorStub = defineComponent({
  name: 'WriterEditor',
  props: { content: { type: Object, default: null } },
  emits: ['ready', 'update'],
  setup(_props, { emit }) {
    onMounted(() => emit('ready', editorAdapter))
    return () => h('div', { class: 'writer-editor-stub' })
  },
})

function group(id: string, name: string) {
  return {
    id,
    workId: 'work-1',
    name,
    sortOrder: 0,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
  }
}

function character(
  id: string,
  name: string,
  options: {
    groupId?: string | null
    aliases?: string[]
    introPreview?: string
    deletedAt?: string | null
  } = {},
) {
  return {
    id,
    workId: 'work-1',
    groupId: options.groupId ?? null,
    name,
    tagline: '',
    aliases: (options.aliases ?? []).map((name) => ({ name, recognize: true })),
    introPreview: options.introPreview ?? '',
    profileDocumentId: null,
    color: '',
    sortOrder: 0,
    revision: 0,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    deletedAt: options.deletedAt ?? null,
    tags: [],
  }
}

function detail(id: string, name: string, groupId: string | null = null) {
  return {
    ...character(id, name, { groupId }),
    introJson: { type: 'doc', content: [] },
    introText: '',
    attributes: [],
  }
}

async function mountPanel() {
  const wrapper = mount(WriterCharacterPanel, {
    attachTo: document.body,
    props: { workId: 'work-1' },
    global: { stubs: { WriterEditor: WriterEditorStub } },
  })

  await flushPromises()
  return wrapper
}

function clickButtonByText(wrapper: ReturnType<typeof mount>, text: string) {
  const button = wrapper.findAll('button').find((item) => item.text().trim() === text)
  expect(button).toBeDefined()
  return button!
}

describe('WriterCharacterPanel 角色面板', () => {
  beforeEach(() => {
    listCharacterGroups.mockReset().mockResolvedValue([])
    listCharacters.mockReset().mockResolvedValue([])
    getCharacter.mockReset().mockImplementation(async (id: string) => detail(id, '角色'))
    createCharacter.mockReset().mockImplementation(async (draft: { name: string }) =>
      detail('new-character', draft.name),
    )
    updateCharacter.mockReset()
    deleteCharacter.mockReset().mockResolvedValue(undefined)
    restoreCharacter.mockReset().mockResolvedValue(detail('c1', '林砚'))
    purgeCharacter.mockReset().mockResolvedValue(undefined)
    createCharacterGroup.mockReset()
    renameCharacterGroup.mockReset()
    deleteCharacterGroup.mockReset()
    reorderCharacterGroups.mockReset()
    reorderCharacters.mockReset()
    listCharacterAppearances.mockReset().mockResolvedValue([])
    scanCharacterAppearances.mockReset().mockResolvedValue([])
    listCharacterRelations.mockReset().mockResolvedValue([])
    createCharacterRelation.mockReset()
    updateCharacterRelation.mockReset()
    deleteCharacterRelation.mockReset().mockResolvedValue(undefined)
  })

  afterEach(() => {
    document.body.innerHTML = ''
    vi.restoreAllMocks()
  })

  it('按分组展示角色并把未分组角色放在最前', async () => {
    listCharacterGroups.mockResolvedValue([group('g1', '主角')])
    listCharacters.mockResolvedValue([
      character('c1', '林砚', { groupId: 'g1', aliases: ['小砚'] }),
      character('c2', '周野'),
    ])

    const wrapper = await mountPanel()

    expect(wrapper.text()).toContain('主角')
    expect(wrapper.text()).toContain('未分组')
    expect(wrapper.text()).toContain('林砚')
    expect(wrapper.text()).toContain('小砚')
    expect(wrapper.text()).toContain('周野')

    wrapper.unmount()
  })

  it('搜索可以匹配别名', async () => {
    listCharacters.mockResolvedValue([
      character('c1', '林砚', { aliases: ['小砚'] }),
      character('c2', '周野'),
    ])

    const wrapper = await mountPanel()
    await wrapper.get('input[placeholder="搜索角色"]').setValue('小砚')

    expect(wrapper.text()).toContain('林砚')
    expect(wrapper.text()).not.toContain('周野')

    wrapper.unmount()
  })

  it('新建角色提交到当前作品', async () => {
    const wrapper = await mountPanel()

    await wrapper.get('[aria-label="新建角色"]').trigger('click')
    await flushPromises()

    const nameInput = document.body.querySelector(
      'input[placeholder="角色名字"]',
    ) as HTMLInputElement
    nameInput.value = '新角色'
    nameInput.dispatchEvent(new Event('input'))
    await flushPromises()

    const save = Array.from(document.body.querySelectorAll('button')).find(
      (item) => item.textContent?.trim() === '保存',
    )
    expect(save).toBeDefined()
    save!.dispatchEvent(new MouseEvent('click', { bubbles: true }))
    await flushPromises()

    expect(createCharacter).toHaveBeenCalledWith(
      expect.objectContaining({ workId: 'work-1', name: '新角色' }),
    )
    expect(wrapper.text()).toContain('新角色')

    wrapper.unmount()
  })

  it('删除角色前确认并移出列表', async () => {
    vi.spyOn(window, 'confirm').mockReturnValue(true)
    listCharacters.mockResolvedValue([character('c1', '林砚')])

    const wrapper = await mountPanel()
    const remove = wrapper.find('[title="删除角色"]')
    await remove.trigger('click')
    await flushPromises()

    expect(deleteCharacter).toHaveBeenCalledWith('c1')
    expect(wrapper.text()).not.toContain('林砚')

    wrapper.unmount()
  })

  it('回收站可以恢复角色', async () => {
    listCharacters.mockImplementation(async (_workId: string, status: string) =>
      status === 'deleted' ? [character('c1', '林砚', { deletedAt: '2026-01-02T00:00:00Z' })] : [],
    )

    const wrapper = await mountPanel()
    await wrapper.get('[aria-label="更多"]').trigger('click')
    await clickButtonByText(wrapper, '回收站').trigger('click')
    await flushPromises()

    expect(wrapper.text()).toContain('林砚')

    await clickButtonByText(wrapper, '恢复').trigger('click')
    await flushPromises()

    expect(restoreCharacter).toHaveBeenCalledWith('c1')

    wrapper.unmount()
  })
})
