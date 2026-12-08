import { beforeEach, describe, expect, it, vi } from 'vitest'

const { getDocument, exportMarkdownFile, exportTextFile, serializeDocumentToMarkdown } =
  vi.hoisted(() => ({
    getDocument: vi.fn(),
    exportMarkdownFile: vi.fn(),
    exportTextFile: vi.fn(),
    serializeDocumentToMarkdown: vi.fn(),
  }))

vi.mock('@/features/writer/services/documents', () => ({ getDocument }))
vi.mock('@/features/writer/services/documentMarkdown', () => ({
  exportMarkdownFile,
  exportTextFile,
}))
vi.mock('@/features/writer/services/editor/markdownConversion', () => ({
  serializeDocumentToMarkdown,
}))

import {
  prepareChapterExport,
  writeChapterExport,
} from '@/features/writer/services/chapterExport'

const detail = {
  id: 'doc-1',
  workId: 'work-1',
  folderId: null,
  title: '第一章',
  contentJson: { type: 'doc', content: [] },
  contentText: '第一段\n第二段',
  wordCount: 6,
  revision: 1,
  sortOrder: 0,
  preview: '第一段',
  createdAt: '2026-01-01T00:00:00Z',
  updatedAt: '2026-01-01T00:00:00Z',
  deletedAt: null,
}

describe('chapterExport', () => {
  beforeEach(() => {
    getDocument.mockReset()
    exportMarkdownFile.mockReset()
    exportTextFile.mockReset()
    serializeDocumentToMarkdown.mockReset()
  })

  it('TXT 使用服务端派生纯文本，不产生降级 warning', async () => {
    getDocument.mockResolvedValue(detail)

    const prepared = await prepareChapterExport('doc-1', 'txt')

    expect(prepared).toEqual({ content: '第一段\n第二段', warnings: [] })
    expect(getDocument).toHaveBeenCalledWith('doc-1')
    expect(serializeDocumentToMarkdown).not.toHaveBeenCalled()
  })

  it('Markdown 复用编辑器序列化并返回 warning', async () => {
    getDocument.mockResolvedValue(detail)
    serializeDocumentToMarkdown.mockReturnValue({
      markdown: '# 第一章\n\n第一段',
      warnings: ['节点「table」不在 Markdown 支持范围内，导出时可能丢失。'],
    })

    const prepared = await prepareChapterExport('doc-1', 'md')

    expect(prepared.content).toBe('# 第一章\n\n第一段')
    expect(prepared.warnings).toHaveLength(1)
  })

  it('按格式选择写入命令', async () => {
    exportTextFile.mockResolvedValue({ path: 'a.txt', bytes: 1 })
    exportMarkdownFile.mockResolvedValue({ path: 'a.md', bytes: 1 })

    await writeChapterExport('a.txt', 'txt', '正文')
    await writeChapterExport('a.md', 'md', '# 正文')

    expect(exportTextFile).toHaveBeenCalledWith('a.txt', '正文')
    expect(exportMarkdownFile).toHaveBeenCalledWith('a.md', '# 正文')
  })
})
