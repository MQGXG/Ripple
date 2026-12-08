import { beforeEach, describe, expect, it, vi } from 'vitest'

const { invokeCommand } = vi.hoisted(() => ({ invokeCommand: vi.fn() }))

vi.mock('@/services/ipc/invoke', () => ({ invokeCommand }))

import { Commands } from '@/services/ipc/commands'
import {
  cleanupDocumentHistory,
  getDocumentHistoryStats,
} from '@/features/writer/services/documentHistory'

const stats = {
  totalCount: 12,
  totalBytes: 2048,
  autoCount: 8,
  manualCount: 4,
  documentCount: 3,
  documentBytes: 512,
  documentAutoCount: 2,
  documentManualCount: 1,
  oldestAt: '2026-01-01T00:00:00Z',
  newestAt: '2026-01-02T00:00:00Z',
}

describe('documentHistory service', () => {
  beforeEach(() => {
    invokeCommand.mockReset()
  })

  it('读取历史统计', async () => {
    invokeCommand.mockResolvedValue(stats)

    const result = await getDocumentHistoryStats('doc-1')

    expect(invokeCommand).toHaveBeenCalledWith(Commands.documentsHistoryStats, {
      input: { documentId: 'doc-1' },
    })
    expect(result.totalBytes).toBe(2048)
    expect(result.documentCount).toBe(3)
  })

  it('清理时传递范围与天数', async () => {
    invokeCommand.mockResolvedValue({ removed: 2, freedBytes: 1024 })

    const result = await cleanupDocumentHistory({
      scope: 'olderThan',
      olderThanDays: 30,
    })

    expect(invokeCommand).toHaveBeenCalledWith(Commands.documentsHistoryCleanup, {
      input: {
        scope: 'olderThan',
        documentId: undefined,
        olderThanDays: 30,
      },
    })
    expect(result).toEqual({ removed: 2, freedBytes: 1024 })
  })
})
