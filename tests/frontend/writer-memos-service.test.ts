import { beforeEach, describe, expect, it, vi } from 'vitest'

const { invokeCommand } = vi.hoisted(() => ({ invokeCommand: vi.fn() }))

vi.mock('@/services/ipc/invoke', () => ({ invokeCommand }))

import { Commands } from '@/services/ipc/commands'
import {
  createMemo,
  deleteMemo,
  listMemos,
  renameMemo,
  updateMemo,
} from '@/features/writer/services/memos'

const memoDetail = {
  id: 'memo-1',
  title: '灵感',
  preview: '记录一个场景',
  wordCount: 6,
  revision: 0,
  createdAt: '2026-12-09T00:00:00Z',
  updatedAt: '2026-12-09T00:00:00Z',
  deletedAt: null,
  contentJson: {
    type: 'doc',
    content: [{ type: 'paragraph', content: [{ type: 'text', text: '记录一个场景' }] }],
  },
  contentText: '记录一个场景',
}

describe('memos service', () => {
  beforeEach(() => {
    invokeCommand.mockReset()
  })

  it('lists memos with status, query and pagination', async () => {
    invokeCommand.mockResolvedValue({ items: [memoDetail], total: 1 })

    const page = await listMemos({
      status: 'deleted',
      query: '灵感',
      limit: 20,
      offset: 40,
    })

    expect(invokeCommand).toHaveBeenCalledWith(Commands.memosList, {
      input: { status: 'deleted', query: '灵感', limit: 20, offset: 40 },
    })
    expect(page.total).toBe(1)
    expect(page.items[0]?.title).toBe('灵感')
  })

  it('creates a memo with optional draft fields', async () => {
    invokeCommand.mockResolvedValue(memoDetail)

    const memo = await createMemo()

    expect(invokeCommand).toHaveBeenCalledWith(Commands.memosCreate, {
      input: { title: undefined, contentJson: undefined },
    })
    expect(memo.id).toBe('memo-1')
  })

  it('updates content with optimistic revision', async () => {
    invokeCommand.mockResolvedValue({ ...memoDetail, revision: 1 })

    const memo = await updateMemo({
      id: 'memo-1',
      baseRevision: 0,
      contentJson: { type: 'doc', content: [] },
    })

    expect(invokeCommand).toHaveBeenCalledWith(Commands.memosUpdate, {
      input: {
        id: 'memo-1',
        baseRevision: 0,
        contentJson: { type: 'doc', content: [] },
      },
    })
    expect(memo.revision).toBe(1)
  })

  it('renames and deletes by id', async () => {
    invokeCommand.mockResolvedValue({ ...memoDetail, title: '新标题' })

    const renamed = await renameMemo('memo-1', '新标题')
    expect(invokeCommand).toHaveBeenCalledWith(Commands.memosRename, {
      input: { id: 'memo-1', title: '新标题' },
    })
    expect(renamed.title).toBe('新标题')

    await deleteMemo('memo-1')
    expect(invokeCommand).toHaveBeenCalledWith(Commands.memosDelete, { id: 'memo-1' })
  })
})
