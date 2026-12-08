import { beforeEach, describe, expect, it, vi } from 'vitest'

const { listDocuments, listDocumentTree, listDocumentFolders, reorderDocuments } = vi.hoisted(
  () => ({
    listDocuments: vi.fn(),
    listDocumentTree: vi.fn(),
    listDocumentFolders: vi.fn(),
    reorderDocuments: vi.fn(),
  }),
)

vi.mock('@/features/writer/services/documents', () => ({
  createDocument: vi.fn(),
  deleteDocument: vi.fn(),
  getDocument: vi.fn(),
  listDocuments,
  listDocumentTree,
  moveDocument: vi.fn(),
  purgeDocument: vi.fn(),
  renameDocument: vi.fn(),
  reorderDocuments,
  restoreDocument: vi.fn(),
}))

vi.mock('@/features/writer/services/documentFolders', () => ({
  createDocumentFolder: vi.fn(),
  deleteDocumentFolder: vi.fn(),
  listDocumentFolders,
  renameDocumentFolder: vi.fn(),
}))

import { useWriterWorkspace } from '@/features/writer/composables/useWriterWorkspace'
import type { DocumentDetail, DocumentSummary, DocumentTreeItem } from '@/types/app'

function treeItem(
  id: string,
  sortOrder: number,
  folderId: string | null = null,
  title = id,
): DocumentTreeItem {
  return {
    id,
    workId: 'work-1',
    folderId,
    title,
    sortOrder,
    wordCount: 0,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
  }
}

function summary(id: string, sortOrder: number): DocumentSummary {
  return {
    ...treeItem(id, sortOrder),
    revision: 0,
    preview: '',
    deletedAt: null,
  }
}

function detail(id: string, title: string): DocumentDetail {
  return {
    ...summary(id, 0),
    title,
    contentJson: {},
    contentText: '',
  }
}

async function setupWorkspace() {
  listDocumentTree.mockResolvedValue([treeItem('a', 0), treeItem('b', 1), treeItem('c', 2)])
  listDocuments.mockResolvedValue([])
  listDocumentFolders.mockResolvedValue([])

  const workspace = useWriterWorkspace('work-1')
  await workspace.refresh()

  return workspace
}

describe('useWriterWorkspace 章节排序', () => {
  beforeEach(() => {
    listDocuments.mockReset()
    listDocumentTree.mockReset()
    listDocumentFolders.mockReset()
    reorderDocuments.mockReset()
  })

  it('拖拽后先更新本地顺序，再把新顺序提交给后端', async () => {
    reorderDocuments.mockResolvedValue(undefined)
    const workspace = await setupWorkspace()

    await workspace.reorderDocumentList(['c', 'a', 'b'])

    expect(workspace.documents.value.map((document) => document.id)).toEqual(['c', 'a', 'b'])
    expect(reorderDocuments).toHaveBeenCalledWith('work-1', ['c', 'a', 'b'])
    expect(workspace.error.value).toBeNull()
  })

  it('后端失败时恢复原顺序并提示错误', async () => {
    reorderDocuments.mockRejectedValue({ code: 'DOCUMENT_INVALID_INPUT', message: '顺序无效' })
    const workspace = await setupWorkspace()

    await workspace.reorderDocumentList(['c', 'a', 'b'])

    expect(workspace.documents.value.map((document) => document.id)).toEqual(['a', 'b', 'c'])
    expect(workspace.error.value).toBe('顺序无效')
  })

  it('顺序未覆盖当前全部章节时不提交', async () => {
    const workspace = await setupWorkspace()

    await workspace.reorderDocumentList(['a', 'b'])

    expect(reorderDocuments).not.toHaveBeenCalled()
    expect(workspace.documents.value.map((document) => document.id)).toEqual(['a', 'b', 'c'])
  })

  it('本地预览标题和字数会即时同步到列表', async () => {
    const workspace = await setupWorkspace()
    workspace.applySavedDocument(detail('a', '旧标题'))

    workspace.previewActiveDocument({ title: '新标题', wordCount: 42 })

    expect(workspace.activeDocument.value?.title).toBe('新标题')
    expect(workspace.activeDocument.value?.wordCount).toBe(42)

    const item = workspace.documents.value.find((document) => document.id === 'a')
    expect(item?.title).toBe('新标题')
    expect(item?.wordCount).toBe(42)
  })
})

describe('useWriterWorkspace 长目录与搜索', () => {
  beforeEach(() => {
    listDocuments.mockReset()
    listDocumentTree.mockReset()
    listDocumentFolders.mockReset()
    reorderDocuments.mockReset()
  })

  it('活动章节使用轻量目录，按文件夹过滤', async () => {
    listDocumentTree.mockResolvedValue([treeItem('a', 0, 'folder-1'), treeItem('b', 1, 'folder-2')])
    listDocuments.mockResolvedValue([])
    listDocumentFolders.mockResolvedValue([])

    const workspace = useWriterWorkspace('work-1')
    await workspace.selectFolder('folder-1')

    expect(listDocumentTree).toHaveBeenCalledWith('work-1')
    expect(workspace.documents.value.map((document) => document.id)).toEqual(['a'])
  })

  it('搜索只过滤本地目录，不重复请求后端', async () => {
    const workspace = await setupWorkspace()
    const calls = listDocumentTree.mock.calls.length

    workspace.query.value = 'B'

    expect(workspace.documents.value.map((document) => document.id)).toEqual(['b'])
    expect(listDocumentTree.mock.calls.length).toBe(calls)
  })

  it('搜索时禁止拖拽排序', async () => {
    const workspace = await setupWorkspace()
    workspace.query.value = 'a'

    await workspace.reorderDocumentList(['a', 'b', 'c'])

    expect(reorderDocuments).not.toHaveBeenCalled()
  })

  it('回收站仍使用删除列表', async () => {
    listDocumentTree.mockResolvedValue([])
    listDocuments.mockResolvedValue([summary('deleted-1', 0)])
    listDocumentFolders.mockResolvedValue([])

    const workspace = useWriterWorkspace('work-1')
    await workspace.setTrash(true)

    expect(listDocuments).toHaveBeenCalledWith({
      workId: 'work-1',
      status: 'deleted',
      limit: 500,
    })
    expect(workspace.documents.value.map((document) => document.id)).toEqual(['deleted-1'])
  })
})
