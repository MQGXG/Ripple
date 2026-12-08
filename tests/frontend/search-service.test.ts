import { beforeEach, describe, expect, it, vi } from 'vitest'

const { invokeCommand } = vi.hoisted(() => ({ invokeCommand: vi.fn() }))

vi.mock('@/services/ipc/invoke', () => ({ invokeCommand }))

import { Commands } from '@/services/ipc/commands'
import { searchAll } from '@/features/search/services/search'

describe('search service', () => {
  beforeEach(() => {
    invokeCommand.mockReset()
  })

  it('调用 search_all 并解析分组结果字段', async () => {
    invokeCommand.mockResolvedValue([
      {
        kind: 'document',
        id: 'doc-1',
        title: '第一章',
        snippet: '江湖夜雨十年灯',
        bookId: null,
        workId: 'work-1',
        documentId: 'doc-1',
      },
    ])

    const results = await searchAll('江湖', 20)

    expect(invokeCommand).toHaveBeenCalledWith(Commands.searchAll, {
      input: { query: '江湖', limit: 20, workId: null },
    })
    expect(results[0]?.kind).toBe('document')
    expect(results[0]?.workId).toBe('work-1')
  })

  it('传入作品 ID 时只搜索该作品', async () => {
    invokeCommand.mockResolvedValue([])

    await searchAll('江湖', 50, 'work-1')

    expect(invokeCommand).toHaveBeenCalledWith(Commands.searchAll, {
      input: { query: '江湖', limit: 50, workId: 'work-1' },
    })
  })
})
