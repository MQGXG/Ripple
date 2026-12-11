import { beforeEach, describe, expect, it, vi } from 'vitest'

const { invokeCommand } = vi.hoisted(() => ({
  invokeCommand: vi.fn(),
}))

vi.mock('@/services/ipc/invoke', () => ({ invokeCommand }))

import { Commands } from '@/services/ipc/commands'
import {
  beginWriterImport,
  cancelWriterImport,
  finishWriterImport,
  readWriterImportBatch,
  stageWriterImportBatch,
} from '@/features/writer/services/writerWorks'

describe('写作导入 service', () => {
  beforeEach(() => {
    invokeCommand.mockReset()
  })

  it('begin / read / cancel 分批导入接口', async () => {
    invokeCommand
      .mockResolvedValueOnce({
        sessionId: 's1',
        title: '书',
        author: null,
        description: null,
        format: 'markdown',
        totalChapters: 2,
        warnings: [],
      })
      .mockResolvedValueOnce([
        { index: 0, title: '第1章', text: '正文', volumeTitle: null },
      ])
      .mockResolvedValueOnce(undefined)

    const session = await beginWriterImport('C:/books/book.docx')
    const chapters = await readWriterImportBatch(session.sessionId, 0, 50)
    await cancelWriterImport(session.sessionId)

    expect(invokeCommand).toHaveBeenNthCalledWith(1, Commands.writerImportBegin, {
      input: { path: 'C:/books/book.docx' },
    })
    expect(invokeCommand).toHaveBeenNthCalledWith(2, Commands.writerImportReadBatch, {
      input: { sessionId: 's1', offset: 0, limit: 50 },
    })
    expect(invokeCommand).toHaveBeenNthCalledWith(3, Commands.writerImportCancel, {
      input: { sessionId: 's1' },
    })
    expect(chapters[0]?.title).toBe('第1章')
  })

  it('stage 调用 writer_import_stage_batch 并返回已暂存数量', async () => {
    invokeCommand.mockResolvedValue(2)

    const staged = await stageWriterImportBatch('s1', [
      { title: '第1章', contentJson: { type: 'doc', content: [] }, volumeTitle: '第一卷' },
      { title: '第2章', contentJson: { type: 'doc', content: [] } },
    ])

    expect(invokeCommand).toHaveBeenCalledWith(Commands.writerImportStageBatch, {
      input: {
        sessionId: 's1',
        chapters: [
          { title: '第1章', contentJson: { type: 'doc', content: [] }, volumeTitle: '第一卷' },
          { title: '第2章', contentJson: { type: 'doc', content: [] } },
        ],
      },
    })
    expect(staged).toBe(2)
  })

  it('finish 调用 writer_import_finish 并解析落库结果', async () => {
    invokeCommand.mockResolvedValue({
      workId: 'work-1',
      chapters: 2,
      documentIds: ['doc-1', 'doc-2'],
      appended: false,
    })

    const result = await finishWriterImport({
      sessionId: 's1',
      title: '龙族',
      author: '江南',
    })

    expect(invokeCommand).toHaveBeenCalledWith(Commands.writerImportFinish, {
      input: {
        sessionId: 's1',
        title: '龙族',
        author: '江南',
        description: null,
      },
    })
    expect(result).toEqual({
      workId: 'work-1',
      chapters: 2,
      documentIds: ['doc-1', 'doc-2'],
      appended: false,
    })
  })
})
