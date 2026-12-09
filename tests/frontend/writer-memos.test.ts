import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'

const { listMemos, deleteMemo, restoreMemo, purgeMemo, updateMemo } = vi.hoisted(() => ({
  listMemos: vi.fn(),
  deleteMemo: vi.fn(),
  restoreMemo: vi.fn(),
  purgeMemo: vi.fn(),
  updateMemo: vi.fn(),
}))

vi.mock('@/features/writer/services/memos', () => ({
  listMemos,
  deleteMemo,
  restoreMemo,
  purgeMemo,
  updateMemo,
}))

import { useWriterMemos } from '@/features/writer/composables/useWriterMemos'
import { useMemoAutoSave } from '@/features/writer/composables/useMemoAutoSave'
import type { MemoDetail, MemoSummary } from '@/types/app'

function summary(id: string, overrides: Partial<MemoSummary> = {}): MemoSummary {
  return {
    id,
    title: id,
    preview: id,
    wordCount: 2,
    revision: 0,
    createdAt: '2026-12-09T00:00:00Z',
    updatedAt: '2026-12-09T00:00:00Z',
    deletedAt: null,
    ...overrides,
  }
}

function detail(id: string, overrides: Partial<MemoDetail> = {}): MemoDetail {
  return {
    ...summary(id),
    contentJson: { type: 'doc', content: [] },
    contentText: '',
    ...overrides,
  }
}

describe('useWriterMemos', () => {
  beforeEach(() => {
    listMemos.mockReset().mockResolvedValue({ items: [summary('m1')], total: 1 })
    deleteMemo.mockReset().mockResolvedValue(undefined)
    restoreMemo.mockReset().mockResolvedValue(detail('m1'))
    purgeMemo.mockReset().mockResolvedValue(undefined)
  })

  it('loads the active list and patches saved entries in place', async () => {
    const memos = useWriterMemos()

    await memos.load()
    expect(listMemos).toHaveBeenCalledWith({
      status: 'active',
      query: '',
      limit: 20,
      offset: 0,
    })
    expect(memos.total.value).toBe(1)
    expect(memos.memos.value.map((memo) => memo.id)).toEqual(['m1'])

    memos.patch(detail('m1', { title: '新标题', preview: '新预览', revision: 2 }))
    expect(memos.memos.value[0]?.title).toBe('新标题')
    expect(memos.memos.value[0]?.revision).toBe(2)
  })

  it('switches to trash and reloads', async () => {
    const memos = useWriterMemos()

    await memos.setStatus('deleted')

    expect(listMemos).toHaveBeenLastCalledWith({
      status: 'deleted',
      query: '',
      limit: 20,
      offset: 0,
    })
  })

  it('deletes a memo and reloads the list', async () => {
    const memos = useWriterMemos()

    await memos.remove('m1')

    expect(deleteMemo).toHaveBeenCalledWith('m1')
    expect(listMemos).toHaveBeenCalledTimes(1)
  })

  it('keeps the previous list when loading fails', async () => {
    const memos = useWriterMemos()
    await memos.load()

    listMemos.mockRejectedValueOnce({ code: 'SYSTEM_DATABASE_ERROR', message: 'boom' })
    await memos.load()

    expect(memos.error.value?.code).toBe('SYSTEM_DATABASE_ERROR')
    expect(memos.memos.value.map((memo) => memo.id)).toEqual(['m1'])
  })

  it('loads the requested page and exposes page items', async () => {
    listMemos.mockResolvedValue({ items: [summary('m21')], total: 200 })
    const memos = useWriterMemos()
    await memos.load()

    await memos.setPage(2)

    expect(listMemos).toHaveBeenLastCalledWith({
      status: 'active',
      query: '',
      limit: 20,
      offset: 20,
    })
    expect(memos.page.value).toBe(2)
    expect(memos.totalPages.value).toBe(10)
    expect(memos.pageItems.value).toEqual([1, 2, 3, 'ellipsis', 10])
  })

  it('steps back to the previous page when deleting the last card', async () => {
    listMemos.mockImplementation(
      async (filter: { offset?: number } | undefined) => ({
        items: filter?.offset === 20 ? [summary('last')] : [summary('m1')],
        total: 21,
      }),
    )
    const memos = useWriterMemos()
    await memos.load()
    await memos.setPage(2)

    await memos.remove('last')

    expect(memos.page.value).toBe(1)
    expect(listMemos).toHaveBeenLastCalledWith({
      status: 'active',
      query: '',
      limit: 20,
      offset: 0,
    })
  })
})

describe('useMemoAutoSave', () => {
  beforeEach(() => {
    updateMemo.mockReset()
  })

  it('saves content and updates revision', async () => {
    updateMemo.mockResolvedValue(detail('m1', { revision: 1, contentText: '新内容' }))
    const memoId = ref<string | null>('m1')
    const baseRevision = ref(0)
    const onSaved = vi.fn()
    const autoSave = useMemoAutoSave({
      memoId,
      baseRevision,
      getContent: () => ({ type: 'doc', content: [] }),
      onSaved,
    })

    autoSave.markDirty()
    await autoSave.saveNow()

    expect(updateMemo).toHaveBeenCalledWith({
      id: 'm1',
      baseRevision: 0,
      contentJson: { type: 'doc', content: [] },
    })
    expect(baseRevision.value).toBe(1)
    expect(autoSave.status.value).toBe('saved')
    expect(onSaved).toHaveBeenCalled()
  })

  it('reports memo revision conflicts', async () => {
    updateMemo.mockRejectedValue({
      code: 'MEMO_REVISION_CONFLICT',
      message: 'conflict',
      details: { currentRevision: 3 },
    })
    const memoId = ref<string | null>('m1')
    const baseRevision = ref(0)
    const autoSave = useMemoAutoSave({
      memoId,
      baseRevision,
      getContent: () => ({ type: 'doc', content: [] }),
      onSaved: vi.fn(),
    })

    autoSave.markDirty()
    await autoSave.saveNow()

    expect(autoSave.status.value).toBe('conflict')
    expect(autoSave.conflictRevision.value).toBe(3)
    expect(autoSave.isDirty.value).toBe(true)
  })
})
