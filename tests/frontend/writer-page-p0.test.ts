// 本测试需要多个轻量桩组件挂载 WriterPage，不受单文件单组件规则约束。
/* eslint-disable vue/one-component-per-file */
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const {
  listWriterWorks,
  listDocuments,
  listDocumentTree,
  listDocumentFolders,
  listDocumentVersions,
  getDocument,
  getDocumentWordTotal,
  renameDocument,
  updateDocument,
  deleteDocument,
  replace,
  push,
} = vi.hoisted(() => ({
  listWriterWorks: vi.fn(),
  listDocuments: vi.fn(),
  listDocumentTree: vi.fn(),
  listDocumentFolders: vi.fn(),
  listDocumentVersions: vi.fn(),
  getDocument: vi.fn(),
  getDocumentWordTotal: vi.fn(),
  renameDocument: vi.fn(),
  updateDocument: vi.fn(),
  deleteDocument: vi.fn(),
  replace: vi.fn(),
  push: vi.fn(),
}))

vi.mock('vue-router', () => ({
  useRoute: () => ({ params: { workId: 'work-hidden' }, query: {} }),
  useRouter: () => ({ replace, push }),
  onBeforeRouteLeave: vi.fn(),
}))

vi.mock('@/features/writer/services/writerWorks', () => ({
  listWriterWorks,
  prepareWriterImport: vi.fn(),
  appendWriterImport: vi.fn(),
}))

vi.mock('@/features/writer/services/documents', () => ({
  createDocument: vi.fn(),
  deleteDocument,
  getDocument,
  getDocumentWordTotal,
  listDocuments,
  listDocumentTree,
  moveDocument: vi.fn(),
  purgeDocument: vi.fn(),
  renameDocument,
  reorderDocuments: vi.fn(),
  restoreDocument: vi.fn(),
  updateDocument,
}))

vi.mock('@/features/writer/services/documentFolders', () => ({
  createDocumentFolder: vi.fn(),
  deleteDocumentFolder: vi.fn(),
  listDocumentFolders,
  renameDocumentFolder: vi.fn(),
}))

vi.mock('@/features/writer/services/documentVersions', () => ({
  createDocumentVersion: vi.fn(),
  getDocumentVersion: vi.fn(),
  listDocumentVersions,
  restoreDocumentVersion: vi.fn(),
}))

vi.mock('@/features/writer/services/documentAssets', () => ({
  uploadDocumentAsset: vi.fn(),
}))

vi.mock('@/features/writer/services/documentMarkdown', () => ({
  exportMarkdownFile: vi.fn(),
  readMarkdownFile: vi.fn(),
}))

vi.mock('@/features/writer/services/writerFonts', () => ({
  listWriterFonts: vi.fn().mockResolvedValue([]),
  importWriterFont: vi.fn(),
  deleteWriterFont: vi.fn(),
}))

vi.mock('@/features/writer/services/writerSounds', () => ({
  listWriterSounds: vi.fn().mockResolvedValue([]),
  importWriterSound: vi.fn(),
  deleteWriterSound: vi.fn(),
}))

vi.mock('@/services/ipc/assets', () => ({
  libraryAssetUrl: (path: string) => path,
}))

vi.mock('@/platform/dialog', () => ({
  open: vi.fn(),
  save: vi.fn(),
}))

vi.mock('@/platform/window', () => ({
  getCurrentWindow: () => ({
    onCloseRequested: async () => () => {},
    close: vi.fn(),
  }),
}))

vi.mock('@/services/settings', () => ({
  getSetting: (key: string) =>
    key === 'ui.writer.feedback'
      ? JSON.stringify({
          soundEnabled: false,
          soundPreset: 'piano',
          volume: 0.6,
          playbackRate: 1,
          effectPreset: 'confetti',
        })
      : null,
  setSetting: vi.fn(),
  SettingsKeys: {
    writerTypography: 'ui.writer.typography',
    writerSidebarFolds: 'ui.writer.sidebarFolds',
    writerView: 'ui.writer.view',
    writerFeedback: 'ui.writer.feedback',
    writerSensitiveWords: 'ui.writer.sensitiveWords',
  },
}))

import { useAppTitle } from '@/app/composables/useAppTitle'
import WriterPage from '@/features/writer/pages/WriterPage.vue'

const hiddenWork = {
  id: 'work-hidden',
  title: '隐藏作品',
  author: null,
  description: null,
  coverPath: null,
  groupId: null,
  sortOrder: 0,
  hiddenAt: '2026-01-01T00:00:00Z',
  volumeCount: 0,
  chapterCount: 1,
  wordCount: 2,
  createdAt: '2026-01-01T00:00:00Z',
  updatedAt: '2026-01-01T00:00:00Z',
  deletedAt: null,
}

const chapter = {
  id: 'doc-1',
  workId: 'work-hidden',
  folderId: null,
  title: '第一章',
  wordCount: 2,
  revision: 0,
  sortOrder: 0,
  preview: '内容',
  createdAt: '2026-01-01T00:00:00Z',
  updatedAt: '2026-01-01T00:00:00Z',
  deletedAt: null,
}

const detail = {
  ...chapter,
  contentJson: { type: 'doc', content: [] },
  contentText: '内容',
}

const editorAdapter = {
  getJSON: () => ({ type: 'doc', content: [] }),
  getText: () => '内容',
  setImage: vi.fn(),
  findText: vi.fn(() => true),
  replaceText: vi.fn(() => true),
  replaceAll: vi.fn(() => 0),
  countMatches: vi.fn(() => 0),
  highlightMatches: vi.fn(() => 0),
  clearMatchHighlights: vi.fn(),
  setSensitiveHighlights: vi.fn(() => 0),
  clearSensitiveHighlights: vi.fn(),
  setCharacterHighlights: vi.fn(() => 0),
  clearCharacterHighlights: vi.fn(),
}

const WriterSidebarStub = defineComponent({
  name: 'WriterSidebar',
  props: {
    documents: { type: Array, default: () => [] },
  },
  emits: ['open-document', 'select-folder', 'open-trash', 'history-document'],
  template: '<div />',
})

const WriterEditorStub = defineComponent({
  name: 'WriterEditor',
  emits: ['ready', 'update', 'blur', 'selection-change'],
  template: '<div><slot name="header" /></div>',
})

const WriterToolbarStub = defineComponent({
  name: 'WriterToolbar',
  emits: ['insert-image'],
  template: '<div><slot name="start" /><slot name="end" /></div>',
})

async function mountPage() {
  const wrapper = mount(WriterPage, {
    global: {
      stubs: {
        WriterSidebar: WriterSidebarStub,
        WriterEditor: WriterEditorStub,
        WriterToolbar: WriterToolbarStub,
        WriterStatusBar: true,
        WriterSettingsPanel: true,
        ChapterHistoryDialog: true,
      },
    },
  })

  await flushPromises()
  return wrapper
}

async function openChapter(wrapper: Awaited<ReturnType<typeof mountPage>>) {
  wrapper.findComponent(WriterSidebarStub).vm.$emit('open-document', 'doc-1')
  await flushPromises()
  wrapper.findComponent(WriterEditorStub).vm.$emit('ready', editorAdapter)
  await flushPromises()
}

describe('WriterPage P0 行为', () => {
  let wrapper: Awaited<ReturnType<typeof mountPage>> | null = null

  beforeEach(() => {
    listWriterWorks.mockResolvedValue([hiddenWork])
    listDocuments.mockResolvedValue([chapter])
    listDocumentTree.mockResolvedValue([chapter])
    listDocumentFolders.mockResolvedValue([])
    listDocumentVersions.mockReset()
    listDocumentVersions.mockResolvedValue([])
    getDocument.mockResolvedValue(detail)
    getDocumentWordTotal.mockResolvedValue(2)
    renameDocument.mockResolvedValue({ ...chapter, title: '新标题' })
    updateDocument.mockResolvedValue({ ...detail, revision: 1 })
    deleteDocument.mockResolvedValue(undefined)
  })

  afterEach(() => {
    wrapper?.unmount()
    wrapper = null
    vi.restoreAllMocks()
  })

  it('通过作品 ID 打开隐藏作品，不会被弹回码字台', async () => {
    wrapper = await mountPage()

    expect(listWriterWorks).toHaveBeenCalledWith(false, true)
    expect(replace).not.toHaveBeenCalledWith({ name: 'writer-desk' })
    // 作品名改由自绘标题栏展示，页面内不再重复渲染。
    expect(useAppTitle().value).toBe('隐藏作品')
  })

  it('删除章节前先提交标题并落盘正文', async () => {
    wrapper = await mountPage()
    await openChapter(wrapper)

    wrapper.findComponent(WriterEditorStub).vm.$emit('update')
    await wrapper.get('input.writer-chapter-title').setValue('新标题')

    vi.spyOn(window, 'confirm').mockReturnValue(true)
    const deleteButton = wrapper.findAll('button').find((button) => button.text() === '删除')
    expect(deleteButton).toBeDefined()

    await deleteButton!.trigger('click')
    await flushPromises()

    expect(renameDocument).toHaveBeenCalledWith('doc-1', '新标题')
    expect(updateDocument).toHaveBeenCalled()
    expect(deleteDocument).toHaveBeenCalledWith('doc-1')
    expect(renameDocument.mock.invocationCallOrder[0]).toBeLessThan(
      deleteDocument.mock.invocationCallOrder[0],
    )
    expect(updateDocument.mock.invocationCallOrder[0]).toBeLessThan(
      deleteDocument.mock.invocationCallOrder[0],
    )
  })

  it('修改标题时左侧列表即时同步', async () => {
    wrapper = await mountPage()
    await openChapter(wrapper)

    await wrapper.get('input.writer-chapter-title').setValue('即时标题')
    await flushPromises()

    const documents = wrapper.findComponent(WriterSidebarStub).props('documents') as Array<{
      id: string
      title: string
    }>
    expect(documents.find((item) => item.id === 'doc-1')?.title).toBe('即时标题')
  })

  it('输入正文时按设置生成码字特效', async () => {
    wrapper = await mountPage()
    await openChapter(wrapper)

    wrapper.findComponent(WriterEditorStub).vm.$emit('typing', {
      text: '测',
      clientX: 120,
      clientY: 200,
      source: 'insert',
    })
    await flushPromises()

    expect(wrapper.findAll('.writer-typing-anchor').length).toBeGreaterThan(0)
  })

  it('右键章节历史直接加载目标章节版本', async () => {
    wrapper = await mountPage()
    await openChapter(wrapper)

    getDocument.mockResolvedValue({ ...detail, id: 'doc-2', title: '第二章' })
    wrapper.findComponent(WriterSidebarStub).vm.$emit('history-document', {
      ...chapter,
      id: 'doc-2',
      title: '第二章',
    })
    await flushPromises()

    expect(getDocument).toHaveBeenCalledWith('doc-2')
    expect(listDocumentVersions).toHaveBeenCalledWith('doc-2', 100)
  })
})
