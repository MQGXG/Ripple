import { beforeEach, describe, expect, it, vi } from 'vitest'

const {
  listDocumentTree,
  listDocumentFolders,
  getDocument,
  exportMarkdownFolder,
  openDialog,
  serializeDocumentToMarkdown,
} = vi.hoisted(() => ({
  listDocumentTree: vi.fn(),
  listDocumentFolders: vi.fn(),
  getDocument: vi.fn(),
  exportMarkdownFolder: vi.fn(),
  openDialog: vi.fn(),
  serializeDocumentToMarkdown: vi.fn(),
}))

vi.mock('@/platform/dialog', () => ({
  open: openDialog,
  save: vi.fn(),
}))

vi.mock('@/features/writer/services/documentFolders', () => ({
  listDocumentFolders,
}))

vi.mock('@/features/writer/services/documentMarkdown', () => ({
  exportMarkdownFile: vi.fn(),
  exportMarkdownFolder,
}))

vi.mock('@/features/writer/services/documents', () => ({
  getDocument,
  listDocumentTree,
}))

vi.mock('@/features/writer/services/editor/markdownConversion', () => ({
  serializeDocumentToMarkdown,
}))

import { exportWriterWorkFolder } from '@/features/writer/services/workExport'

const work = {
  id: 'work-1',
  title: '长篇小说',
  author: null,
  description: null,
  coverPath: null,
  groupId: null,
  sortOrder: 0,
  hiddenAt: null,
  volumeCount: 0,
  chapterCount: 25,
  wordCount: 25,
  createdAt: '2026-01-01T00:00:00Z',
  updatedAt: '2026-01-01T00:00:00Z',
  deletedAt: null,
}

function chapter(index: number) {
  return {
    id: `doc-${index}`,
    workId: 'work-1',
    folderId: null,
    title: `第 ${index} 章`,
    sortOrder: index,
    wordCount: 1,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
  }
}

describe('exportWriterWorkFolder', () => {
  beforeEach(() => {
    listDocumentTree.mockReset()
    listDocumentFolders.mockReset()
    getDocument.mockReset()
    exportMarkdownFolder.mockReset()
    openDialog.mockReset()
    serializeDocumentToMarkdown.mockReset()

    listDocumentTree.mockResolvedValue(
      Array.from({ length: 25 }, (_, index) => chapter(index)),
    )
    listDocumentFolders.mockResolvedValue([])
    openDialog.mockResolvedValue('C:/export')
    getDocument.mockImplementation(async (id: string) => ({
      id,
      workId: 'work-1',
      folderId: null,
      title: `第 ${id.replace('doc-', '')} 章`,
      contentJson: { type: 'doc', content: [] },
      contentText: '正文',
      wordCount: 1,
      revision: 0,
      sortOrder: 0,
      preview: '',
      createdAt: '2026-01-01T00:00:00Z',
      updatedAt: '2026-01-01T00:00:00Z',
      deletedAt: null,
    }))
    serializeDocumentToMarkdown.mockReturnValue({ markdown: '正文', warnings: [] })
    exportMarkdownFolder.mockImplementation(async ({ files }) => ({
      directory: 'C:/export/长篇小说',
      files: files.length,
      bytes: files.reduce(
        (total: number, file: { markdown: string }) => total + file.markdown.length,
        0,
      ),
    }))
  })

  it('按 20 章分批写入，并最后写目录文件', async () => {
    const result = await exportWriterWorkFolder(work)

    expect(exportMarkdownFolder).toHaveBeenCalledTimes(3)

    const [first, second, index] = exportMarkdownFolder.mock.calls
    expect(first?.[0].files).toHaveLength(20)
    expect(second?.[0].files).toHaveLength(5)
    expect(index?.[0].files).toHaveLength(1)
    expect(index?.[0].files[0].filename).toBe('0000-目录.md')
    expect(result).toEqual({
      directory: 'C:/export/长篇小说',
      files: 26,
      warnings: [],
    })
  })
})
