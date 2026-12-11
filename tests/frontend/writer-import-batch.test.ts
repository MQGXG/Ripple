import { beforeEach, describe, expect, it, vi } from 'vitest'

const {
  beginWriterImport,
  readWriterImportBatch,
  stageWriterImportBatch,
  finishWriterImport,
  cancelWriterImport,
  convertWriterImportChapters,
} = vi.hoisted(() => ({
  beginWriterImport: vi.fn(),
  readWriterImportBatch: vi.fn(),
  stageWriterImportBatch: vi.fn(),
  finishWriterImport: vi.fn(),
  cancelWriterImport: vi.fn(),
  convertWriterImportChapters: vi.fn(),
}))

vi.mock('@/features/writer/services/writerWorks', () => ({
  beginWriterImport,
  readWriterImportBatch,
  stageWriterImportBatch,
  finishWriterImport,
  cancelWriterImport,
}))

vi.mock('@/features/writer/services/writerImport', () => ({
  convertWriterImportChapters,
  subscribeWriterImportProgress: vi.fn(async () => () => {}),
  WriterImportCancelledError: class WriterImportCancelledError extends Error {
    constructor() {
      super('导入已取消')
      this.name = 'WriterImportCancelledError'
    }
  },
}))

import { importWriterBook } from '@/features/writer/services/writerImportBatch'

const session = {
  sessionId: 's1',
  title: '书',
  author: null,
  description: null,
  format: 'markdown' as const,
  totalChapters: 3,
  warnings: ['原始 warning'],
}

const chapters = [
  { index: 0, title: '第1章', text: '正文一', volumeTitle: null },
  { index: 1, title: '第2章', text: '正文二', volumeTitle: null },
  { index: 2, title: '第3章', text: '正文三', volumeTitle: null },
]

describe('importWriterBook', () => {
  beforeEach(() => {
    beginWriterImport.mockReset()
    readWriterImportBatch.mockReset()
    stageWriterImportBatch.mockReset()
    finishWriterImport.mockReset()
    cancelWriterImport.mockReset()
    convertWriterImportChapters.mockReset()

    beginWriterImport.mockResolvedValue(session)
    readWriterImportBatch
      .mockResolvedValueOnce(chapters.slice(0, 2))
      .mockResolvedValueOnce(chapters.slice(2))
    convertWriterImportChapters.mockImplementation(
      async (preview: { chapters: typeof chapters }) => ({
        chapters: preview.chapters.map((chapter) => ({
          title: chapter.title,
          contentJson: { type: 'doc', content: [] },
          volumeTitle: chapter.volumeTitle,
        })),
        warnings: [],
      }),
    )
    stageWriterImportBatch.mockResolvedValue(1)
    cancelWriterImport.mockResolvedValue(undefined)
    finishWriterImport.mockResolvedValue({
      workId: 'work-1',
      chapters: 3,
      documentIds: [],
      appended: false,
    })
  })

  it('按批读取、暂存并 finish', async () => {
    const progress: number[] = []
    const result = await importWriterBook('C:/book.docx', {
      onProgress: (completed) => progress.push(completed),
    })

    expect(beginWriterImport).toHaveBeenCalledWith('C:/book.docx', undefined)
    expect(readWriterImportBatch).toHaveBeenNthCalledWith(1, 's1', 0, 50)
    expect(readWriterImportBatch).toHaveBeenNthCalledWith(2, 's1', 2, 50)
    expect(stageWriterImportBatch).toHaveBeenCalledTimes(2)
    expect(finishWriterImport).toHaveBeenCalledWith({
      sessionId: 's1',
      title: '书',
      author: null,
      description: null,
    })
    expect(cancelWriterImport).not.toHaveBeenCalled()
    expect(result?.workId).toBe('work-1')
    expect(result?.warnings).toEqual(['原始 warning'])
    expect(progress).toEqual([0, 2, 3])
  })

  it('取消时清理会话', async () => {
    await expect(
      importWriterBook('C:/book.docx', { isCancelled: () => true }),
    ).rejects.toThrow('导入已取消')

    expect(cancelWriterImport).toHaveBeenCalledWith('s1')
    expect(stageWriterImportBatch).not.toHaveBeenCalled()
    expect(finishWriterImport).not.toHaveBeenCalled()
  })

  it('警告未确认时取消会话并返回 null', async () => {
    const result = await importWriterBook('C:/book.docx', {
      confirmWarnings: () => false,
    })

    expect(result).toBeNull()
    expect(cancelWriterImport).toHaveBeenCalledWith('s1')
    expect(finishWriterImport).not.toHaveBeenCalled()
  })
})
