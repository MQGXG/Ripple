import { beforeEach, describe, expect, it, vi } from 'vitest'

const { listDocuments, listDocumentFolders, reorderDocuments } = vi.hoisted(() => ({
  listDocuments: vi.fn(),
  listDocumentFolders: vi.fn(),
  reorderDocuments: vi.fn(),
}))

vi.mock('@/features/writer/services/documents', () => ({
  createDocument: vi.fn(),
  deleteDocument: vi.fn(),
  getDocument: vi.fn(),
  listDocuments,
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
import type { DocumentSummary } from '@/types/app'

function summary(id: string, sortOrder: number): DocumentSummary {
  return {
    id,
    workId: 'work-1',
    folderId: null,
    title: id,
    wordCount: 0,
    revision: 0,
    sortOrder,
    preview: '',
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    deletedAt: null,
  }
}

async function setupWorkspace() {
  listDocuments.mockResolvedValue([summary('a', 0), summary('b', 1), summary('c', 2)])
  listDocumentFolders.mockResolvedValue([])

  const workspace = useWriterWorkspace('work-1')
  await workspace.refresh()

  return workspace
}

describe('useWriterWorkspace 章节排序', () => {
  beforeEach(() => {
    listDocuments.mockReset()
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
})
