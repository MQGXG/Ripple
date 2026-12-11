import { beforeEach, describe, expect, it, vi } from 'vitest'

const { listDocumentTree, listDocumentFolders, exportDocx, save } = vi.hoisted(() => ({
  listDocumentTree: vi.fn(),
  listDocumentFolders: vi.fn(),
  exportDocx: vi.fn(),
  save: vi.fn(),
}))

vi.mock('@/platform/dialog', () => ({
  open: vi.fn(),
  save,
}))

vi.mock('@/features/writer/services/documentFolders', () => ({ listDocumentFolders }))

vi.mock('@/features/writer/services/documentMarkdown', () => ({
  exportMarkdownFile: vi.fn(),
  exportMarkdownFolder: vi.fn(),
}))

vi.mock('@/features/writer/services/documentDocx', () => ({ exportDocx }))

vi.mock('@/features/writer/services/documents', () => ({
  getDocument: vi.fn(),
  listDocumentTree,
}))

vi.mock('@/features/writer/services/editor/markdownConversion', () => ({
  serializeDocumentToMarkdown: vi.fn(),
}))

import { exportWriterWorkDocx } from '@/features/writer/services/workExport'
import type { DocumentTreeItem, WriterWork } from '@/types/app'

const work: WriterWork = {
  id: 'work-1',
  title: '观澜作品',
  author: '作者',
  description: '简介',
  coverPath: null,
  groupId: null,
  sortOrder: 0,
  hiddenAt: null,
  volumeCount: 0,
  chapterCount: 2,
  wordCount: 100,
  createdAt: '2026-01-01T00:00:00Z',
  updatedAt: '2026-01-02T00:00:00Z',
  deletedAt: null,
}

function chapter(id: string, title: string, sortOrder: number): DocumentTreeItem {
  return {
    id,
    workId: 'work-1',
    folderId: null,
    title,
    wordCount: 10,
    sortOrder,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
  }
}

describe('exportWriterWorkDocx', () => {
  beforeEach(() => {
    listDocumentTree.mockReset()
    listDocumentFolders.mockReset()
    exportDocx.mockReset()
    save.mockReset()

    listDocumentTree.mockResolvedValue([chapter('c2', '第二章', 1), chapter('c1', '第一章', 0)])
    listDocumentFolders.mockResolvedValue([])
  })

  it('按排序后的章节 ID 导出整本 DOCX', async () => {
    save.mockResolvedValue('C:/tmp/观澜作品.docx')
    exportDocx.mockResolvedValue({
      path: 'C:/tmp/观澜作品.docx',
      bytes: 4096,
      chapters: 2,
      warnings: [],
    })

    const result = await exportWriterWorkDocx(work)

    expect(save).toHaveBeenCalledWith({
      defaultPath: '观澜作品.docx',
      filters: [{ name: 'Word 文档', extensions: ['docx'] }],
    })
    expect(exportDocx).toHaveBeenCalledWith({
      path: 'C:/tmp/观澜作品.docx',
      documentIds: ['c1', 'c2'],
      title: '观澜作品',
      author: '作者',
      subtitle: '简介',
      includeChapterTitles: true,
      headingOffset: 1,
      pageBreakBetween: true,
    })
    expect(result).toEqual({
      path: 'C:/tmp/观澜作品.docx',
      chapters: 2,
      warnings: [],
    })
  })

  it('取消保存时不调用导出命令', async () => {
    save.mockResolvedValue(null)

    const result = await exportWriterWorkDocx(work)

    expect(result).toBeNull()
    expect(exportDocx).not.toHaveBeenCalled()
  })

  it('作品没有章节时抛错', async () => {
    listDocumentTree.mockResolvedValue([])

    await expect(exportWriterWorkDocx(work)).rejects.toThrow('这个作品还没有可导出的章节。')
    expect(save).not.toHaveBeenCalled()
  })
})
