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
  listCharacterAppearanceOverview,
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
  listCharacterAppearanceOverview: vi.fn(),
  scanCharacterAppearances: vi.fn(),
  listCharacterRelations: vi.fn(),
  createCharacterRelation: vi.fn(),
  updateCharacterRelation: vi.fn(),
  deleteCharacterRelation: vi.fn(),
}))

const { listOutlineDocuments, createDocument } = vi.hoisted(() => ({
  listOutlineDocuments: vi.fn<(workId: string) => Promise<unknown[]>>(async () => []),
  createDocument: vi.fn(),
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
  listCharacterAppearanceOverview,
  scanCharacterAppearances,
  listCharacterRelations,
  createCharacterRelation,
  updateCharacterRelation,
  deleteCharacterRelation,
}))

vi.mock('@/features/writer/services/documents', () => ({
  listOutlineDocuments,
  createDocument,
}))

import WriterCharacterDialog from '@/features/writer/components/WriterCharacterDialog.vue'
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
    profileDocumentId?: string | null
    tagline?: string
    tags?: string[]
  } = {},
) {
  return {
    id,
    workId: 'work-1',
    groupId: options.groupId ?? null,
    name,
    tagline: options.tagline ?? '',
    aliases: (options.aliases ?? []).map((name) => ({ name, recognize: true })),
    introPreview: options.introPreview ?? '',
    profileDocumentId: options.profileDocumentId ?? null,
    color: '',
    sortOrder: 0,
    revision: 0,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    deletedAt: options.deletedAt ?? null,
    tags: (options.tags ?? []).map((name) => ({
      id: `tag-${name}`,
      name,
      createdAt: '2026-01-01T00:00:00Z',
    })),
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

function outlineItem(
  id: string,
  title: string,
  category: 'work' | 'volume' | 'chapter' | 'idea' | 'character' | 'other' = 'other',
) {
  return {
    id,
    workId: 'work-1',
    title,
    category,
    sortOrder: 0,
    wordCount: 0,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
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

/** 打开角色卡片右键菜单，返回 Teleport 到 body 的菜单项。 */
async function openCardMenu(wrapper: ReturnType<typeof mount>, name: string) {
  const card = wrapper.findAll('li').find((item) => item.text().includes(name))
  expect(card).toBeDefined()
  await card!.trigger('contextmenu')
  await flushPromises()
  return Array.from(document.body.querySelectorAll<HTMLElement>('[role="menuitem"]'))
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
    listCharacterAppearanceOverview.mockReset().mockResolvedValue([])
    scanCharacterAppearances.mockReset().mockResolvedValue([])
    listCharacterRelations.mockReset().mockResolvedValue([])
    createCharacterRelation.mockReset()
    updateCharacterRelation.mockReset()
    deleteCharacterRelation.mockReset().mockResolvedValue(undefined)
    listOutlineDocuments.mockReset().mockResolvedValue([])
    createDocument.mockReset()
    createDocument.mockReset()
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

  it('卡片展示标签胶囊与出场统计，未扫描时按 0 计', async () => {
    listCharacters.mockResolvedValue([
      character('c1', '墨鱼', { tagline: '天赋异禀', tags: ['路人', '游侠', '剑客'] }),
      character('c2', '熊铁', { tags: ['隐士高人铁匠'] }),
    ])
    listCharacterAppearanceOverview.mockResolvedValue([
      { characterId: 'c1', documentCount: 1, totalCount: 6 },
    ])

    const wrapper = await mountPanel()
    // 模板换行会带上多余空白，先压缩再断言。
    const text = wrapper.text().replace(/\s+/g, '')

    expect(text).toContain('路人')
    expect(text).toContain('游侠')
    // 第三个标签折叠为 +1，完整标签名放在 title 里。
    expect(text).toContain('+1')
    expect(text).toContain('天赋异禀')
    expect(text).toContain('出场6次·涉及1章')
    expect(text).toContain('出场0次·涉及0章')
    expect(text).not.toContain('剑客')

    wrapper.unmount()
  })

  it('单击角色只打开只读详情，点「编辑角色」才进入表单', async () => {
    listCharacters.mockResolvedValue([
      character('c1', '墨鱼', { tagline: '天赋异禀', tags: ['路人'] }),
    ])
    getCharacter.mockResolvedValue({
      ...detail('c1', '墨鱼'),
      tagline: '天赋异禀',
      attributes: [{ key: '年龄', value: '20' }],
    })

    const wrapper = await mountPanel()
    const card = wrapper.findAll('li').find((item) => item.text().includes('墨鱼'))
    expect(card).toBeDefined()

    // 卡片正文按钮：单击只打开只读详情，不应进入出场记录。
    await card!.findAll('button')[0].trigger('click')
    await flushPromises()

    expect(wrapper.text()).toContain('正文高亮颜色')
    expect(wrapper.text()).toContain('自定义属性')
    expect(wrapper.text()).toContain('年龄')
    expect(wrapper.find('input[placeholder="角色名字"]').exists()).toBe(false)
    expect(listCharacterAppearances).not.toHaveBeenCalled()

    // 详情里的「编辑角色」才切换到编辑表单。
    await clickButtonByText(wrapper, '编辑角色').trigger('click')
    await flushPromises()

    expect(wrapper.find('input[placeholder="角色名字"]').exists()).toBe(true)
    expect((wrapper.get('input[placeholder="角色名字"]').element as HTMLInputElement).value).toBe(
      '墨鱼',
    )

    wrapper.unmount()
  })

  it('只读详情进入编辑，保存后回到详情', async () => {
    listCharacters.mockResolvedValue([character('c1', '墨鱼')])
    const loaded = { ...detail('c1', '墨鱼'), introText: '旧简介' }
    getCharacter.mockResolvedValue(loaded)
    updateCharacter.mockResolvedValue({ ...loaded, tagline: '新的一句话' })

    const wrapper = await mountPanel()
    const card = wrapper.findAll('li').find((item) => item.text().includes('墨鱼'))
    await card!.findAll('button')[0].trigger('click')
    await flushPromises()

    await clickButtonByText(wrapper, '编辑角色').trigger('click')
    await flushPromises()

    // 调色板之外的颜色：通过取色器的十六进制输入写入。
    await wrapper.get('[aria-label="自定义正文高亮颜色"]').trigger('click')
    await flushPromises()
    const hexInput = document.body.querySelector(
      'input[aria-label="十六进制颜色"]',
    ) as HTMLInputElement
    expect(hexInput).not.toBeNull()
    hexInput.value = '#123456'
    hexInput.dispatchEvent(new Event('input'))
    hexInput.dispatchEvent(new Event('change'))
    await flushPromises()

    await wrapper.get('input[placeholder="用一句话概括这个角色"]').setValue('新的一句话')
    await clickButtonByText(wrapper, '保存').trigger('click')
    await flushPromises()

    expect(updateCharacter).toHaveBeenCalledWith(
      expect.objectContaining({ id: 'c1', tagline: '新的一句话', color: '#123456' }),
    )
    // 保存后回到只读详情，而不是直接关掉。
    expect(wrapper.find('input[placeholder="角色名字"]').exists()).toBe(false)
    expect(wrapper.text()).toContain('新的一句话')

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

  it('已绑定设定大纲的角色可通过右键菜单打开大纲', async () => {
    listCharacters.mockResolvedValue([
      character('c1', '林砚', { profileDocumentId: 'doc-9' }),
    ])

    const wrapper = await mountPanel()
    const items = await openCardMenu(wrapper, '林砚')

    const openProfile = items.find((item) => item.textContent?.includes('打开角色设定大纲'))
    expect(openProfile).toBeDefined()

    openProfile!.dispatchEvent(new MouseEvent('click', { bubbles: true }))
    await flushPromises()

    expect(wrapper.emitted('openProfileDocument')).toEqual([['doc-9']])

    wrapper.unmount()
  })

  it('未绑定设定大纲的角色右键菜单不出现打开大纲', async () => {
    listCharacters.mockResolvedValue([character('c1', '林砚')])

    const wrapper = await mountPanel()
    const items = await openCardMenu(wrapper, '林砚')
    const labels = items.map((item) => item.textContent?.trim())

    expect(labels).toContain('编辑角色')
    expect(labels).toContain('出场记录')
    expect(labels?.some((label) => label?.includes('设定大纲'))).toBe(false)

    wrapper.unmount()
  })

  it('出场记录里点击章节会请求打开对应文档', async () => {
    listCharacters.mockResolvedValue([character('c1', '林砚')])
    listCharacterAppearances.mockResolvedValue([
      { documentId: 'doc-1', documentTitle: '第一章', occurrenceCount: 3 },
    ])

    const wrapper = await mountPanel()
    await wrapper.get('[title="出场统计"]').trigger('click')
    await flushPromises()

    const chapter = wrapper.find('[title="打开《第一章》"]')
    expect(chapter.exists()).toBe(true)
    await chapter.trigger('click')
    await flushPromises()

    expect(wrapper.emitted('openDocument')).toEqual([['doc-1']])

    wrapper.unmount()
  })

  it('角色设定大纲只在绑定已保存时提供打开入口', async () => {
    listOutlineDocuments.mockResolvedValue([
      outlineItem('doc-1', '林砚设定', 'other'),
      outlineItem('doc-2', '第二章', 'chapter'),
    ])

    const bound = { ...detail('c1', '林砚'), profileDocumentId: 'doc-1' }
    const wrapper = mount(WriterCharacterDialog, {
      attachTo: document.body,
      props: {
        open: false,
        workId: 'work-1',
        groups: [],
        character: bound,
        defaultGroupId: null,
        saving: false,
        error: null,
      },
      global: { stubs: { WriterEditor: WriterEditorStub } },
    })
    await wrapper.setProps({ open: true })
    await flushPromises()

    const openButton = wrapper.findAll('button').find((item) => item.text().trim() === '打开')
    expect(openButton).toBeDefined()
    await openButton!.trigger('click')

    expect(wrapper.emitted('openProfileDocument')).toEqual([['doc-1']])

    // 换成另一篇未保存的文档后，打开入口必须收起，避免丢失表单内容。
    const selector = wrapper
      .findAll('button')
      .find((item) => item.text().includes('林砚设定'))
    await selector!.trigger('click')
    await flushPromises()

    const second = wrapper.findAll('button').find((item) => item.text().includes('第二章'))
    await second!.trigger('click')
    await flushPromises()

    expect(wrapper.findAll('button').some((item) => item.text().trim() === '打开')).toBe(false)
    expect(wrapper.text()).toContain('保存后即可从角色档案直接打开这篇大纲。')

    wrapper.unmount()
  })

  it('角色分组弹窗可选择与新建分组', async () => {
    createCharacterGroup.mockResolvedValue({
      ...group('g2', '主角'),
    })

    const wrapper = mount(WriterCharacterDialog, {
      attachTo: document.body,
      props: {
        open: false,
        workId: 'work-1',
        groups: [group('g1', '配角')],
        character: detail('c1', '墨鱼'),
        defaultGroupId: null,
        saving: false,
        error: null,
      },
      global: { stubs: { WriterEditor: WriterEditorStub } },
    })
    await wrapper.setProps({ open: true })
    await flushPromises()

    // 打开分组弹窗并选择已有分组。
    await wrapper.get('[aria-label="选择角色分组"]').trigger('click')
    await flushPromises()
    const existing = wrapper.findAll('button').find((item) => item.text().trim() === '配角')
    expect(existing).toBeDefined()
    await existing!.trigger('click')
    await flushPromises()

    expect(wrapper.get('[aria-label="选择角色分组"]').text()).toContain('配角')

    // 弹窗内新建分组：创建后自动选中并通知外层刷新。
    await wrapper.get('[aria-label="选择角色分组"]').trigger('click')
    const createEntry = wrapper.findAll('button').find((item) => item.text().includes('新建分组'))
    expect(createEntry).toBeDefined()
    await createEntry!.trigger('click')
    await flushPromises()

    const input = document.body.querySelector(
      'input[placeholder="分组名称"]',
    ) as HTMLInputElement
    expect(input).not.toBeNull()
    input.value = '主角'
    input.dispatchEvent(new Event('input'))
    await flushPromises()

    const confirm = Array.from(document.body.querySelectorAll('button')).find(
      (item) => item.textContent?.trim() === '创建',
    )
    expect(confirm).toBeDefined()
    confirm!.click()
    await flushPromises()

    expect(createCharacterGroup).toHaveBeenCalledWith('work-1', '主角')
    expect(wrapper.emitted('groupsChanged')).toHaveLength(1)
    expect(wrapper.get('[aria-label="选择角色分组"]').text()).toContain('主角')

    await clickButtonByText(wrapper, '保存').trigger('click')

    expect(wrapper.emitted('save')?.[0]?.[0]).toMatchObject({ groupId: 'g2' })

    wrapper.unmount()
  })

  it('新建角色设定大纲会创建大纲文档并绑定', async () => {
    createDocument.mockResolvedValue({
      ...detail('c1', '墨鱼'),
      id: 'new-outline',
      title: '墨鱼设定',
      contentJson: { type: 'doc', content: [] },
      contentText: '',
    })

    const wrapper = mount(WriterCharacterDialog, {
      attachTo: document.body,
      props: {
        open: false,
        workId: 'work-1',
        groups: [],
        character: detail('c1', '墨鱼'),
        defaultGroupId: null,
        saving: false,
        error: null,
      },
      global: { stubs: { WriterEditor: WriterEditorStub } },
    })
    await wrapper.setProps({ open: true })
    await flushPromises()

    // 打开设定大纲选择器并新建，创建的是大纲文档而不是章节。
    const profileTrigger = wrapper
      .findAll('button')
      .find((item) => item.text().includes('未绑定'))
    expect(profileTrigger).toBeDefined()
    await profileTrigger!.trigger('click')
    await flushPromises()

    const create = wrapper.findAll('button').find((item) => item.text().includes('新建角色设定大纲'))
    expect(create).toBeDefined()
    await create!.trigger('click')
    await flushPromises()

    expect(createDocument).toHaveBeenCalledWith(
      expect.objectContaining({ workId: 'work-1', title: '墨鱼设定', outlineKind: 'other' }),
    )
    expect(wrapper.text()).toContain('墨鱼设定')

    wrapper.unmount()
  })
})
