import { beforeEach, describe, expect, it, vi } from 'vitest'

const { invokeCommand } = vi.hoisted(() => ({ invokeCommand: vi.fn() }))

vi.mock('@/services/ipc/invoke', () => ({ invokeCommand }))

import { Commands } from '@/services/ipc/commands'
import { getDocumentVersion } from '@/features/writer/services/documentVersions'

describe('documentVersions service', () => {
  beforeEach(() => {
    invokeCommand.mockReset()
  })

  it('读取版本全文', async () => {
    invokeCommand.mockResolvedValue({
      id: 'version-1',
      documentId: 'doc-1',
      versionNumber: 2,
      isAuto: false,
      changeSummary: '手动快照',
      contentJson: { type: 'doc', content: [] },
      contentText: '正文',
      wordCount: 2,
      createdAt: '2026-12-08T00:00:00Z',
    })

    const detail = await getDocumentVersion('doc-1', 'version-1')

    expect(invokeCommand).toHaveBeenCalledWith(Commands.documentsGetVersion, {
      input: { documentId: 'doc-1', versionId: 'version-1' },
    })
    expect(detail.versionNumber).toBe(2)
    expect(detail.contentText).toBe('正文')
  })
})
