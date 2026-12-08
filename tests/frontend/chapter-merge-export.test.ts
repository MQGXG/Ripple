import { beforeEach, describe, expect, it, vi } from 'vitest'

const { getDocument, exportMarkdownFile, exportTextFile, serializeDocumentToMarkdown } = vi.hoisted(
  () => ({
    getDocument: vi.fn(),
    exportMarkdownFile: vi.fn(),
    exportTextFile: vi.fn(),
    serializeDocumentToMarkdown: vi.fn(),
  }),
)

vi.mock('@/features/writer/services/documents', () => ({ getDocument }))
vi.mock('@/features/writer/services/documentMarkdown', () => ({
  exportMarkdownFile,
  exportTextFile,
}))
vi.mock('@/features/writer/services/editor/markdownConversion', () => ({
  serializeDocumentToMarkdown,
}))

import {
  prepareMergeChapterExport,
  writeMergeChapterExport,
} from '@/features/writer/services/chapterMergeExport'
import type { DocumentTreeItem } from '@/types/app'

function chapter(id: string, title: string): DocumentTreeItem {
  return {
    id,
    workId: 'work-1',
    folderId: null,
    title,
    wordCount: 10,
    sortOrder: 0,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
  }
}

function detail(id: string, title: string, text: string) {
  return {
    id,
    workId: 'work-1',
    folderId: null,
    title,
    contentJson: { type: 'doc', content: [] },
    contentText: text,
    wordCount: text.length,
    revision: 0,
    sortOrder: 0,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    deletedAt: null,
  }
}

describe('chapterMergeExport', () => {
  beforeEach(() => {
    getDocument.mockReset()
    exportMarkdownFile.mockReset()
    exportTextFile.mockReset()
    serializeDocumentToMarkdown.mockReset()
  })

  it('TXT 按传入顺序合并章节标题与正文', async () => {
    getDocument.mockImplementation((id: string) =>
      Promise.resolve(
        id === 'a' ? detail('a', '第一章', '正文 A') : detail('b', '第二章', '正文 B'),
      ),
    )

    const result = await prepareMergeChapterExport(
      [chapter('a', '第一章'), chapter('b', '第二章')],
      'txt',
    )

    expect(result.chapters).toBe(2)
    expect(result.content).toContain('第一章\n\n正文 A')
    expect(result.content).toContain('第二章\n\n正文 B')
    expect(result.content.indexOf('正文 A')).toBeLessThan(result.content.indexOf('正文 B'))
    expect(result.warnings).toEqual([])
  })

  it('Markdown 使用转换结果并收集 warning', async () => {
    getDocument.mockResolvedValue(detail('a', '第一章', '正文 A'))
    serializeDocumentToMarkdown.mockReturnValue({
      markdown: '转换后的正文',
      warnings: ['图片已降级'],
    })

    const result = await prepareMergeChapterExport([chapter('a', '第一章')], 'md')

    expect(result.content).toContain('## 第一章')
    expect(result.content).toContain('转换后的正文')
    expect(result.warnings).toEqual(['第一章：图片已降级'])
  })

  it('按格式写入文件', async () => {
    exportTextFile.mockResolvedValue({ path: 'a.txt', bytes: 1 })
    exportMarkdownFile.mockResolvedValue({ path: 'a.md', bytes: 1 })

    await writeMergeChapterExport('a.txt', 'txt', '内容')
    await writeMergeChapterExport('a.md', 'md', '内容')

    expect(exportTextFile).toHaveBeenCalledWith('a.txt', '内容')
    expect(exportMarkdownFile).toHaveBeenCalledWith('a.md', '内容')
  })
})
