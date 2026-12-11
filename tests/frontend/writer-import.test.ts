import { beforeEach, describe, expect, it, vi } from 'vitest'

const { invokeCommand } = vi.hoisted(() => ({
  invokeCommand: vi.fn(),
}))

vi.mock('@/services/ipc/invoke', () => ({ invokeCommand }))

import { Commands } from '@/services/ipc/commands'
import {
  appendWriterImport,
  beginWriterImport,
  cancelWriterImport,
  commitWriterImport,
  prepareWriterImport,
  readWriterImportBatch,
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

  it('prepare 调用 writer_import_prepare 并解析章节', async () => {
    invokeCommand.mockResolvedValue({
      title: '龙族',
      author: '江南',
      description: null,
      format: 'plain',
      chapters: [{ title: '第1章', text: '正文', volumeTitle: null }],
      warnings: [],
    })

    const preview = await prepareWriterImport('C:/books/龙族.txt')

    expect(invokeCommand).toHaveBeenCalledWith(Commands.writerImportPrepare, {
      input: { path: 'C:/books/龙族.txt' },
    })
    expect(preview.title).toBe('龙族')
    expect(preview.chapters).toHaveLength(1)
  })

  it('commit 调用 writer_import_commit 并返回作品信息', async () => {
    invokeCommand.mockResolvedValue({
      workId: 'work-1',
      title: '龙族',
      chapters: 2,
    })

    const result = await commitWriterImport({
      title: '龙族',
      author: null,
      description: null,
      chapters: [
        { title: '第1章', contentJson: { type: 'doc', content: [] } },
        { title: '第2章', contentJson: { type: 'doc', content: [] } },
      ],
    })

    expect(invokeCommand).toHaveBeenCalledWith(Commands.writerImportCommit, {
      input: {
        title: '龙族',
        author: null,
        description: null,
        chapters: [
          { title: '第1章', contentJson: { type: 'doc', content: [] } },
          { title: '第2章', contentJson: { type: 'doc', content: [] } },
        ],
      },
    })
    expect(result).toEqual({ workId: 'work-1', title: '龙族', chapters: 2 })
  })

  it('commit 透传 DOCX sourcePath', async () => {
    invokeCommand.mockResolvedValue({
      workId: 'work-1',
      title: '龙族',
      chapters: 1,
    })

    await commitWriterImport({
      title: '龙族',
      chapters: [{ title: '第1章', contentJson: { type: 'doc', content: [] } }],
      sourcePath: 'C:/books/龙族.docx',
    })

    expect(invokeCommand).toHaveBeenCalledWith(Commands.writerImportCommit, {
      input: {
        title: '龙族',
        author: null,
        description: null,
        chapters: [{ title: '第1章', contentJson: { type: 'doc', content: [] } }],
        sourcePath: 'C:/books/龙族.docx',
      },
    })
  })

  it('append 调用 writer_import_append 并返回章节 ID', async () => {
    invokeCommand.mockResolvedValue({
      workId: 'work-1',
      chapters: 1,
      documentIds: ['doc-2'],
    })

    const result = await appendWriterImport({
      workId: 'work-1',
      chapters: [{ title: '第2章', contentJson: { type: 'doc', content: [] } }],
    })

    expect(invokeCommand).toHaveBeenCalledWith(Commands.writerImportAppend, {
      input: {
        workId: 'work-1',
        chapters: [{ title: '第2章', contentJson: { type: 'doc', content: [] } }],
      },
    })
    expect(result).toEqual({
      workId: 'work-1',
      chapters: 1,
      documentIds: ['doc-2'],
    })
  })
})
