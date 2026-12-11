import { beforeEach, describe, expect, it, vi } from 'vitest'

const { invokeCommand } = vi.hoisted(() => ({
  invokeCommand: vi.fn(),
}))

vi.mock('@/services/ipc/invoke', () => ({ invokeCommand }))

import { pickContinueWriting } from '@/features/library/services/continueWriting'
import { listRecentDocuments } from '@/features/writer/services/documents'
import { Commands } from '@/services/ipc/commands'
import type { RecentDocument, WriterWork } from '@/types/app'

function work(overrides: Partial<WriterWork>): WriterWork {
  return {
    id: 'work-1',
    title: '作品一',
    author: null,
    description: null,
    coverPath: null,
    groupId: null,
    sortOrder: 0,
    hiddenAt: null,
    volumeCount: 0,
    chapterCount: 1,
    wordCount: 100,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-02T00:00:00Z',
    deletedAt: null,
    ...overrides,
  }
}

function recent(overrides: Partial<RecentDocument>): RecentDocument {
  return {
    id: 'doc-1',
    workId: 'work-1',
    workTitle: '作品一',
    title: '第一章',
    preview: '正文',
    wordCount: 120,
    updatedAt: '2026-03-01T00:00:00Z',
    ...overrides,
  }
}

describe('首页继续写作', () => {
  beforeEach(() => {
    invokeCommand.mockReset()
  })

  it('优先使用最近编辑的章节', () => {
    const picked = pickContinueWriting(
      [work({})],
      [recent({ id: 'doc-9', title: '第九章', workTitle: '长篇' })],
    )

    expect(picked).toEqual({
      workId: 'work-1',
      documentId: 'doc-9',
      workTitle: '长篇',
      title: '第九章',
      wordCount: 120,
      updatedAt: '2026-03-01T00:00:00Z',
      coverPath: null,
      author: null,
      chapterCount: 1,
      volumeCount: 0,
    })
  })

  it('没有章节时回退到最近更新的作品', () => {
    const picked = pickContinueWriting(
      [
        work({ id: 'older', title: '旧作品', updatedAt: '2026-01-01T00:00:00Z' }),
        work({ id: 'newer', title: '新作品', updatedAt: '2026-02-01T00:00:00Z' }),
      ],
      [],
    )

    expect(picked?.workId).toBe('newer')
    expect(picked?.documentId).toBeNull()
    expect(picked?.title).toBe('新作品')
  })

  it('没有作品时返回 null', () => {
    expect(pickContinueWriting([], [])).toBeNull()
  })

  it('调用 documents_recent 获取最近章节', async () => {
    invokeCommand.mockResolvedValueOnce([recent({})])

    const result = await listRecentDocuments(1)

    expect(invokeCommand).toHaveBeenCalledWith(Commands.documentsRecent, { limit: 1 })
    expect(result[0]?.title).toBe('第一章')
  })
})
