import { beforeEach, describe, expect, it, vi } from 'vitest'

const { invokeCommand } = vi.hoisted(() => ({ invokeCommand: vi.fn() }))

vi.mock('@/services/ipc/invoke', () => ({ invokeCommand }))

import { Commands } from '@/services/ipc/commands'
import { snapshotDocument } from '@/features/writer/services/documentSnapshots'

describe('documentSnapshots service', () => {
  beforeEach(() => {
    invokeCommand.mockReset()
  })

  it('调用 documents_snapshot 并解析路径', async () => {
    invokeCommand.mockResolvedValue({
      skipped: false,
      directory: 'C:/backups/chapters/work-1/doc-1',
      txtPath: 'C:/backups/chapters/work-1/doc-1/a.txt',
      jsonPath: 'C:/backups/chapters/work-1/doc-1/a.json',
    })

    const result = await snapshotDocument('doc-1', {
      force: true,
      minIntervalSeconds: 600,
      retention: 20,
    })

    expect(invokeCommand).toHaveBeenCalledWith(Commands.documentsSnapshot, {
      input: {
        id: 'doc-1',
        force: true,
        minIntervalSeconds: 600,
        retention: 20,
      },
    })
    expect(result.skipped).toBe(false)
    expect(result.txtPath).toContain('.txt')
  })
})
