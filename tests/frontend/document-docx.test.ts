import { beforeEach, describe, expect, it, vi } from 'vitest'

const { invokeCommand } = vi.hoisted(() => ({ invokeCommand: vi.fn() }))

vi.mock('@/services/ipc/invoke', () => ({ invokeCommand }))

import { docxWarningNotice, exportDocx } from '@/features/writer/services/documentDocx'

describe('documentDocx', () => {
  beforeEach(() => {
    invokeCommand.mockReset()
  })

  it('通过 documents_export_docx 传有序章节 ID', async () => {
    invokeCommand.mockResolvedValue({
      path: 'C:/tmp/合集.docx',
      bytes: 2048,
      chapters: 2,
      warnings: [],
    })

    const result = await exportDocx({
      path: 'C:/tmp/合集.docx',
      documentIds: ['c1', 'c2'],
      title: '作品',
      includeChapterTitles: true,
      headingOffset: 1,
      pageBreakBetween: true,
    })

    expect(invokeCommand).toHaveBeenCalledWith('documents_export_docx', {
      input: {
        path: 'C:/tmp/合集.docx',
        documentIds: ['c1', 'c2'],
        title: '作品',
        includeChapterTitles: true,
        headingOffset: 1,
        pageBreakBetween: true,
      },
    })
    expect(result.chapters).toBe(2)
  })

  it('返回结构不符合契约时抛错', async () => {
    invokeCommand.mockResolvedValue({ path: 'C:/tmp/合集.docx' })

    await expect(
      exportDocx({ path: 'C:/tmp/合集.docx', documentIds: ['c1'] }),
    ).rejects.toThrow()
  })

  it('拼接 export warning 提示', () => {
    expect(docxWarningNotice([])).toBe('')
    expect(docxWarningNotice(['图片已跳过'])).toBe('；1 处格式可能丢失（图片已跳过）')
    expect(docxWarningNotice(['a', 'b', 'c', 'd'])).toBe('；4 处格式可能丢失（a；b；c 等）')
  })
})
