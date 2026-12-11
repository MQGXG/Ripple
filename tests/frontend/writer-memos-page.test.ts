import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent, h, onMounted } from 'vue'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const {
  listMemos,
  getMemo,
  createMemo,
  renameMemo,
  deleteMemo,
  restoreMemo,
  purgeMemo,
  updateMemo,
  push,
  replace,
  onCloseRequested,
  close,
  route,
  openDialog,
  saveDialog,
  prepareMemoImport,
  prepareMemoExport,
  writeMemoExport,
  memoExportFilename,
} = vi.hoisted(() => ({
  listMemos: vi.fn(),
  getMemo: vi.fn(),
  createMemo: vi.fn(),
  renameMemo: vi.fn(),
  deleteMemo: vi.fn(),
  restoreMemo: vi.fn(),
  purgeMemo: vi.fn(),
  updateMemo: vi.fn(),
  push: vi.fn(),
  replace: vi.fn(),
  onCloseRequested: vi.fn(async () => () => {}),
  close: vi.fn(),
  route: { query: {} as Record<string, string> },
  openDialog: vi.fn(),
  saveDialog: vi.fn(),
  prepareMemoImport: vi.fn(),
  prepareMemoExport: vi.fn(),
  writeMemoExport: vi.fn(),
  memoExportFilename: vi.fn((title: string, format: string) => `${title}.${format}`),
}))

vi.mock('vue-router', () => ({
  useRoute: () => route,
  useRouter: () => ({ push, replace }),
  onBeforeRouteLeave: vi.fn(),
}))

vi.mock('@/features/writer/services/memos', () => ({
  listMemos,
  getMemo,
  createMemo,
  renameMemo,
  deleteMemo,
  restoreMemo,
  purgeMemo,
  updateMemo,
}))

vi.mock('@/platform/window', () => ({
  getCurrentWindow: () => ({ onCloseRequested, close }),
}))

vi.mock('@/platform/dialog', () => ({
  open: openDialog,
  save: saveDialog,
}))

vi.mock('@/features/writer/services/memoFiles', () => ({
  prepareMemoImport,
  prepareMemoExport,
  writeMemoExport,
  memoExportFilename,
}))

import WriterMemosPage from '@/features/writer/pages/WriterMemosPage.vue'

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

function summary(id: string, title = `备忘录 ${id}`) {
  return {
    id,
    title,
    preview: '预览内容',
    wordCount: 4,
    revision: 0,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    deletedAt: null as string | null,
  }
}

function detail(id: string, title = `备忘录 ${id}`) {
  return {
    ...summary(id, title),
    contentJson: { type: 'doc', content: [] },
    contentText: '',
  }
}

async function mountPage() {
  const wrapper = mount(WriterMemosPage, {
    global: {
      stubs: {
        WriterEditor: WriterEditorStub,
      },
    },
  })

  await flushPromises()
  return wrapper
}

describe('WriterMemosPage 浏览与编辑', () => {
  let wrapper: Awaited<ReturnType<typeof mountPage>> | null = null

  beforeEach(() => {
    route.query = {}
    listMemos.mockReset().mockResolvedValue({ items: [], total: 0 })
    getMemo.mockReset().mockResolvedValue(detail('m1'))
    createMemo.mockReset()
    renameMemo.mockReset()
    deleteMemo.mockReset()
    restoreMemo.mockReset().mockResolvedValue(detail('m1'))
    purgeMemo.mockReset()
    updateMemo.mockReset().mockResolvedValue(detail('m1'))
    push.mockReset()
    replace.mockReset()
    onCloseRequested.mockClear()
    close.mockReset()
    openDialog.mockReset().mockResolvedValue(null)
    saveDialog.mockReset().mockResolvedValue(null)
    prepareMemoImport.mockReset()
    prepareMemoExport.mockReset()
    writeMemoExport.mockReset().mockResolvedValue({ path: '', bytes: 0 })
    memoExportFilename.mockClear()
  })

  afterEach(() => {
    wrapper?.unmount()
    wrapper = null
    vi.restoreAllMocks()
  })

  it('卡片墙展示条目，点击卡片打开编辑弹窗', async () => {
    listMemos.mockResolvedValue({ items: [summary('m1', '灵感')], total: 1 })
    getMemo.mockResolvedValue(detail('m1', '灵感'))

    wrapper = await mountPage()

    expect(wrapper.text()).toContain('灵感')
    const card = wrapper.findAll('article')[0]
    expect(card).toBeDefined()

    await card!.trigger('click')
    await flushPromises()

    expect(getMemo).toHaveBeenCalledWith('m1')
    const dialog = wrapper.get('[role="dialog"]')
    const titleInput = dialog.get('input[type="text"]')
    expect((titleInput.element as HTMLInputElement).value).toBe('灵感')
  })

  it('翻页使用 offset 拉取下一页', async () => {
    const firstPage = Array.from({ length: 20 }, (_, index) => summary(`m${index}`))
    listMemos.mockImplementation(
      async (filter: { offset?: number } | undefined) =>
        filter?.offset === 20
          ? { items: [summary('m21')], total: 21 }
          : { items: firstPage, total: 21 },
    )

    wrapper = await mountPage()

    const next = wrapper.findAll('button').find((button) => button.text() === '下一页')
    await next!.trigger('click')
    await flushPromises()

    expect(listMemos).toHaveBeenLastCalledWith({
      status: 'active',
      query: '',
      limit: 20,
      offset: 20,
    })
    expect(wrapper.text()).toContain('备忘录 m21')
  })

  it('切换回收站并恢复条目', async () => {
    listMemos.mockResolvedValue({ items: [summary('m1')], total: 1 })

    wrapper = await mountPage()

    const trash = wrapper.findAll('button').find((button) => button.text() === '回收站')
    await trash!.trigger('click')
    await flushPromises()

    expect(listMemos).toHaveBeenLastCalledWith({
      status: 'deleted',
      query: '',
      limit: 20,
      offset: 0,
    })

    const restore = wrapper.findAll('button').find((button) => button.text() === '恢复')
    await restore!.trigger('click')
    await flushPromises()

    expect(restoreMemo).toHaveBeenCalledWith('m1')
  })

  it('弹窗内提供富文本工具栏且不提供图片入口', async () => {
    listMemos.mockResolvedValue({ items: [summary('m1', '灵感')], total: 1 })
    getMemo.mockResolvedValue(detail('m1', '灵感'))

    wrapper = await mountPage()
    await wrapper.findAll('article')[0]!.trigger('click')
    await flushPromises()

    const format = wrapper.findAll('button').find((button) => button.text() === '格式')
    await format!.trigger('click')

    expect(wrapper.find('[aria-label="粗体"]').exists()).toBe(true)
    expect(wrapper.find('[aria-label="插入表格"]').exists()).toBe(true)
    expect(wrapper.find('[aria-label="插入图片"]').exists()).toBe(false)
  })

  it('从 Markdown 文件新建备忘录并打开编辑弹窗', async () => {
    listMemos.mockResolvedValue({ items: [], total: 0 })
    openDialog.mockResolvedValue('C:/tmp/灵感.md')
    prepareMemoImport.mockResolvedValue({
      title: '灵感',
      contentJson: { type: 'doc', content: [] },
      warnings: [],
    })
    createMemo.mockResolvedValue(detail('m2', '灵感'))
    getMemo.mockResolvedValue(detail('m2', '灵感'))

    wrapper = await mountPage()

    const importButton = wrapper.findAll('button').find((button) => button.text() === '导入')
    await importButton!.trigger('click')
    await flushPromises()

    expect(openDialog).toHaveBeenCalledWith(
      expect.objectContaining({
        multiple: false,
        filters: [
          { name: 'Markdown / 文本 / Word', extensions: ['md', 'markdown', 'txt', 'docx'] },
        ],
      }),
    )
    expect(createMemo).toHaveBeenCalledWith({
      title: '灵感',
      contentJson: { type: 'doc', content: [] },
    })
    expect(wrapper.find('[role="dialog"]').exists()).toBe(true)
  })

  it('导出当前备忘录并写入所选路径', async () => {
    listMemos.mockResolvedValue({ items: [summary('m1', '灵感')], total: 1 })
    getMemo.mockResolvedValue(detail('m1', '灵感'))
    prepareMemoExport.mockResolvedValue({ content: '# 灵感', warnings: [] })
    saveDialog.mockResolvedValue('C:/tmp/灵感.md')

    wrapper = await mountPage()
    await wrapper.findAll('article')[0]!.trigger('click')
    await flushPromises()

    const exportButton = wrapper.findAll('button').find((button) => button.text() === '导出 Markdown')
    await exportButton!.trigger('click')
    await flushPromises()

    expect(prepareMemoExport).toHaveBeenCalledWith('m1', 'md')
    expect(saveDialog).toHaveBeenCalledWith(
      expect.objectContaining({ defaultPath: '灵感.md' }),
    )
    expect(writeMemoExport).toHaveBeenCalledWith('C:/tmp/灵感.md', 'md', '# 灵感')
  })

  it('通过 ?memo= 打开搜索结果中的备忘录', async () => {
    route.query = { memo: 'm9' }
    listMemos.mockResolvedValue({ items: [summary('m1')], total: 1 })
    getMemo.mockResolvedValue(detail('m9', '搜索结果备忘录'))

    wrapper = await mountPage()

    expect(getMemo).toHaveBeenCalledWith('m9')
    const dialog = wrapper.get('[role="dialog"]')
    expect((dialog.get('input[type="text"]').element as HTMLInputElement).value).toBe(
      '搜索结果备忘录',
    )
  })
})
