import { beforeEach, describe, expect, it, vi } from 'vitest'

const {
  prepareMergeChapterExport,
  writeMergeChapterExport,
  exportMergeChapterDocx,
  listDocumentTree,
  listDocumentFolders,
  save,
} = vi.hoisted(() => ({
  prepareMergeChapterExport: vi.fn(),
  writeMergeChapterExport: vi.fn(),
  exportMergeChapterDocx: vi.fn(),
  listDocumentTree: vi.fn(),
  listDocumentFolders: vi.fn(),
  save: vi.fn(),
}))

vi.mock('@/features/writer/services/chapterMergeExport', () => ({
  prepareMergeChapterExport,
  writeMergeChapterExport,
  exportMergeChapterDocx,
}))

vi.mock('@/features/writer/services/documentDocx', () => ({
  docxWarningNotice: (warnings: string[]) =>
    warnings.length > 0 ? `；${warnings.length} 处格式可能丢失` : '',
}))

vi.mock('@/features/writer/services/documentFolders', () => ({ listDocumentFolders }))
vi.mock('@/features/writer/services/documents', () => ({ listDocumentTree }))
vi.mock('@/features/writer/services/workExport', () => ({
  compareChapterOrder: (a: { sortOrder: number }, b: { sortOrder: number }) =>
    a.sortOrder - b.sortOrder,
}))
vi.mock('@/platform/dialog', () => ({ save }))

import { useMergeExport } from '@/features/writer/composables/useMergeExport'
import type { DocumentFolder, DocumentTreeItem } from '@/types/app'

function chapter(
  id: string,
  title: string,
  sortOrder: number,
  folderId: string | null = null,
): DocumentTreeItem {
  return {
    id,
    workId: 'work-1',
    folderId,
    title,
    wordCount: 10,
    sortOrder,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
  }
}

const volume: DocumentFolder = {
  id: 'f1',
  workId: 'work-1',
  parentId: null,
  name: '第一卷',
  sortOrder: 0,
  documentCount: 2,
  createdAt: '2026-01-01T00:00:00Z',
  updatedAt: '2026-01-01T00:00:00Z',
}

const tree = [chapter('c2', '第二章', 1), chapter('c1', '第一章', 0)]

function createMerge(options: Partial<Parameters<typeof useMergeExport>[0]> = {}) {
  return useMergeExport({
    workId: () => 'work-1',
    activeDocument: () => null,
    ensureSaved: vi.fn(async () => true),
    sanitizeFilename: (value) => value.replace(/[\\/:*?"<>|]/g, '_'),
    ...options,
  })
}

async function opened() {
  const merge = createMerge()

  await merge.openMergeExport()

  return merge
}

describe('useMergeExport', () => {
  beforeEach(() => {
    prepareMergeChapterExport.mockReset()
    writeMergeChapterExport.mockReset()
    exportMergeChapterDocx.mockReset()
    listDocumentTree.mockReset()
    listDocumentFolders.mockReset()
    save.mockReset()

    listDocumentTree.mockResolvedValue(tree)
    listDocumentFolders.mockResolvedValue([] satisfies DocumentFolder[])
  })

  it('打开时按章节顺序填充列表', async () => {
    const merge = await opened()

    expect(merge.open.value).toBe(true)
    expect(merge.chapters.value.map((item) => item.id)).toEqual(['c1', 'c2'])
  })

  it('DOCX 导出按排序后的选中章节传 ID', async () => {
    exportMergeChapterDocx.mockResolvedValue({
      path: 'C:/tmp/合集.docx',
      bytes: 2048,
      chapters: 2,
      warnings: [],
    })
    save.mockResolvedValue('C:/tmp/合集.docx')
    const onNotice = vi.fn()
    const merge = createMerge({ onNotice })

    await merge.openMergeExport()
    await merge.submitMergeExport({ ids: ['c2', 'c1'], format: 'docx', filename: '合集' })

    expect(exportMergeChapterDocx).toHaveBeenCalledWith({
      path: 'C:/tmp/合集.docx',
      documentIds: ['c1', 'c2'],
      volumeTitles: {},
      includeChapterTitles: true,
      headingOffset: 1,
    })
    expect(prepareMergeChapterExport).not.toHaveBeenCalled()
    expect(merge.open.value).toBe(false)
    expect(onNotice).toHaveBeenCalledWith('已导出到 C:/tmp/合集.docx')
  })

  it('把根文件夹作为卷标题传入', async () => {
    listDocumentTree.mockResolvedValue([
      chapter('c1', '第一章', 0, 'f1'),
      chapter('c2', '第二章', 1, 'f1'),
    ])
    listDocumentFolders.mockResolvedValue([volume])
    exportMergeChapterDocx.mockResolvedValue({
      path: 'C:/tmp/合集.docx',
      bytes: 2048,
      chapters: 2,
      warnings: [],
    })
    save.mockResolvedValue('C:/tmp/合集.docx')
    const merge = createMerge()

    await merge.openMergeExport()
    await merge.submitMergeExport({ ids: ['c1', 'c2'], format: 'docx', filename: '合集' })

    expect(exportMergeChapterDocx).toHaveBeenCalledWith(
      expect.objectContaining({ volumeTitles: { f1: '第一卷' } }),
    )
  })

  it('DOCX warning 会拼进导出提示', async () => {
    exportMergeChapterDocx.mockResolvedValue({
      path: 'C:/tmp/合集.docx',
      bytes: 2048,
      chapters: 2,
      warnings: ['链接 X 协议不受支持'],
    })
    save.mockResolvedValue('C:/tmp/合集.docx')
    const onNotice = vi.fn()
    const merge = createMerge({ onNotice })

    await merge.openMergeExport()
    await merge.submitMergeExport({ ids: ['c1'], format: 'docx', filename: '合集' })

    expect(onNotice).toHaveBeenCalledWith('已导出到 C:/tmp/合集.docx；1 处格式可能丢失')
  })

  it('未选择章节时报错且不调用导出', async () => {
    const merge = await opened()

    await merge.submitMergeExport({ ids: [], format: 'docx', filename: '合集' })

    expect(merge.error.value).toBe('请至少选择一个章节。')
    expect(exportMergeChapterDocx).not.toHaveBeenCalled()
  })
})
