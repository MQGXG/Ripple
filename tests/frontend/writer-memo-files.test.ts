import { describe, expect, it, vi } from 'vitest'

const { readMarkdownFile, readTextFile, getMemo } = vi.hoisted(() => ({
  readMarkdownFile: vi.fn(),
  readTextFile: vi.fn(),
  getMemo: vi.fn(),
}))

vi.mock('@/features/writer/services/documentMarkdown', async () => {
  const actual = await vi.importActual<
    typeof import('@/features/writer/services/documentMarkdown')
  >('@/features/writer/services/documentMarkdown')

  return {
    ...actual,
    readMarkdownFile,
    readTextFile,
  }
})

vi.mock('@/features/writer/services/memos', () => ({
  getMemo,
}))

import {
  memoExportFilename,
  prepareMemoExport,
  prepareMemoImport,
} from '@/features/writer/services/memoFiles'

describe('memo markdown / text import and export', () => {
  it('converts a markdown file into a memo titled after the filename', async () => {
    readMarkdownFile.mockResolvedValue({
      filename: '灵感.md',
      text: '# 标题\n\n**粗体** 正文',
    })

    const prepared = await prepareMemoImport('/tmp/灵感.md')

    expect(prepared.title).toBe('灵感')
    expect(prepared.warnings).toEqual([])
    expect(prepared.contentJson.type).toBe('doc')
    expect(JSON.stringify(prepared.contentJson)).toContain('粗体')
  })

  it('converts a plain text file, one non-empty line per paragraph', async () => {
    readTextFile.mockResolvedValue({
      filename: '片段.txt',
      text: '第一行\n\n第二行\n',
    })

    const prepared = await prepareMemoImport('/tmp/片段.txt')

    expect(prepared.title).toBe('片段')
    expect(prepared.warnings).toEqual([])
    expect(prepared.contentJson).toEqual({
      type: 'doc',
      content: [
        { type: 'paragraph', content: [{ type: 'text', text: '第一行' }] },
        { type: 'paragraph', content: [{ type: 'text', text: '第二行' }] },
      ],
    })
  })

  it('serializes a memo to markdown and falls back to plain text for txt', async () => {
    getMemo.mockResolvedValue({
      id: 'm1',
      title: '灵感',
      contentJson: {
        type: 'doc',
        content: [
          {
            type: 'paragraph',
            content: [{ type: 'text', text: '正文内容' }],
          },
        ],
      },
      contentText: '正文内容',
    })

    const markdown = await prepareMemoExport('m1', 'md')
    expect(markdown.content).toContain('正文内容')
    expect(markdown.warnings).toEqual([])

    const text = await prepareMemoExport('m1', 'txt')
    expect(text).toEqual({ content: '正文内容', warnings: [] })
    expect(getMemo).toHaveBeenCalledWith('m1')
  })

  it('builds a safe filename from the memo title', () => {
    expect(memoExportFilename('灵感', 'md')).toBe('灵感.md')
    expect(memoExportFilename('a/b:c*?', 'txt')).toBe('a_b_c__.txt')
    expect(memoExportFilename('   ', 'md')).toBe('无标题备忘录.md')
  })
})
