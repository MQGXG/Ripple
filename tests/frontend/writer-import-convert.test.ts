import { beforeEach, describe, expect, it, vi } from 'vitest'

const { parseMarkdownToDocument, plainTextToDocument } = vi.hoisted(() => ({
  parseMarkdownToDocument: vi.fn(),
  plainTextToDocument: vi.fn(),
}))

vi.mock('@/features/writer/services/editor/markdownConversion', () => ({
  parseMarkdownToDocument,
}))

vi.mock('@/features/writer/services/plainText', () => ({
  plainTextToDocument,
}))

import { convertWriterImportChapters } from '@/features/writer/services/writerImport'
import type { WriterImportPreview } from '@/types/app'

function preview(format: 'plain' | 'markdown'): WriterImportPreview {
  return {
    title: '书',
    author: null,
    description: null,
    format,
    chapters: [
      { title: '第1章', text: '正文一', volumeTitle: null },
      { title: '第2章', text: '正文二', volumeTitle: null },
    ],
    warnings: ['原始 warning'],
  }
}

describe('convertWriterImportChapters', () => {
  beforeEach(() => {
    parseMarkdownToDocument.mockReset()
    plainTextToDocument.mockReset()
  })

  it('Markdown 章节复用编辑器转换并合并 warning', () => {
    parseMarkdownToDocument
      .mockReturnValueOnce({
        contentJson: { type: 'doc', content: [] },
        warnings: ['格式 warning'],
      })
      .mockReturnValueOnce({
        contentJson: { type: 'doc', content: [] },
        warnings: [],
      })

    const converted = convertWriterImportChapters(preview('markdown'))

    expect(converted.chapters).toHaveLength(2)
    expect(converted.warnings).toEqual(['原始 warning', '格式 warning'])
    expect(parseMarkdownToDocument).toHaveBeenCalledWith('正文一')
  })

  it('纯文本章节走 plainTextToDocument', () => {
    plainTextToDocument.mockReturnValue({ type: 'doc', content: [] })

    const converted = convertWriterImportChapters(preview('plain'))

    expect(converted.chapters).toHaveLength(2)
    expect(converted.warnings).toEqual(['原始 warning'])
    expect(plainTextToDocument).toHaveBeenCalledWith('正文一')
    expect(parseMarkdownToDocument).not.toHaveBeenCalled()
  })

  it('保留 DOCX 分卷标题', () => {
    plainTextToDocument.mockReturnValue({ type: 'doc', content: [] })
    const source = preview('plain')
    source.chapters = [
      { title: '第1章', text: '正文一', volumeTitle: '第一卷' },
      { title: '第2章', text: '正文二', volumeTitle: null },
    ]

    const converted = convertWriterImportChapters(source)

    expect(converted.chapters[0]?.volumeTitle).toBe('第一卷')
    expect(converted.chapters[1]?.volumeTitle).toBeNull()
  })
})
