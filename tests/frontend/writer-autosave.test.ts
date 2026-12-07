import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'

const { updateDocument } = vi.hoisted(() => ({
  updateDocument: vi.fn(),
}))

vi.mock('@/features/writer/services/documents', () => ({
  updateDocument,
}))

import { useWriterAutoSave } from '@/features/writer/composables/useWriterAutoSave'

function deferred<T>() {
  let resolve!: (value: T) => void
  let reject!: (reason?: unknown) => void
  const promise = new Promise<T>((res, rej) => {
    resolve = res
    reject = rej
  })

  return { promise, resolve, reject }
}

function setup() {
  const documentId = ref<string | null>('doc-1')
  const baseRevision = ref(0)
  const onSaved = vi.fn()
  const autoSave = useWriterAutoSave({
    documentId,
    baseRevision,
    getContent: () => ({ type: 'doc', content: [] }),
    onSaved,
  })

  return { documentId, baseRevision, onSaved, autoSave }
}

describe('useWriterAutoSave', () => {
  beforeEach(() => {
    updateDocument.mockReset()
  })

  it('saves dirty content and updates revision', async () => {
    updateDocument.mockResolvedValue({
      id: 'doc-1',
      revision: 2,
      updatedAt: '2026-01-01T00:00:00Z',
    })
    const { baseRevision, autoSave, onSaved } = setup()

    autoSave.markDirty()
    expect(autoSave.isDirty.value).toBe(true)
    expect(autoSave.status.value).toBe('dirty')

    await autoSave.saveNow()

    expect(updateDocument).toHaveBeenCalledWith({
      id: 'doc-1',
      baseRevision: 0,
      contentJson: { type: 'doc', content: [] },
    })
    expect(baseRevision.value).toBe(2)
    expect(autoSave.isDirty.value).toBe(false)
    expect(autoSave.status.value).toBe('saved')
    expect(onSaved).toHaveBeenCalled()
  })

  it('keeps dirty content and reports revision conflict', async () => {
    updateDocument.mockRejectedValue({
      code: 'DOCUMENT_REVISION_CONFLICT',
      message: 'conflict',
      details: { currentRevision: 3 },
    })
    const { baseRevision, autoSave } = setup()

    autoSave.markDirty()
    await autoSave.saveNow()

    expect(baseRevision.value).toBe(0)
    expect(autoSave.isDirty.value).toBe(true)
    expect(autoSave.status.value).toBe('conflict')
    expect(autoSave.conflictRevision.value).toBe(3)

    autoSave.markDirty()
    expect(autoSave.status.value).toBe('conflict')
    expect(updateDocument).toHaveBeenCalledTimes(1)
  })

  it('keeps dirty content on generic save failure', async () => {
    updateDocument.mockRejectedValue({
      code: 'SYSTEM_DATABASE_ERROR',
      message: 'database error',
    })
    const { autoSave } = setup()

    autoSave.markDirty()
    await autoSave.saveNow()

    expect(autoSave.isDirty.value).toBe(true)
    expect(autoSave.status.value).toBe('error')
    expect(autoSave.saveError.value?.code).toBe('SYSTEM_DATABASE_ERROR')
  })

  it('does not save empty or conflict states', async () => {
    const { documentId, autoSave } = setup()
    documentId.value = null

    autoSave.markDirty()
    await autoSave.saveNow()
    expect(updateDocument).not.toHaveBeenCalled()
  })

  it('waits for an in-flight save before flush resolves', async () => {
    const pending = deferred<{ id: string; revision: number; updatedAt: string }>()
    updateDocument.mockReturnValueOnce(pending.promise)
    const { autoSave } = setup()

    autoSave.markDirty()
    const saving = autoSave.saveNow()

    let flushed = false
    const flushing = autoSave.flush().then(() => {
      flushed = true
    })

    await Promise.resolve()
    expect(flushed).toBe(false)

    pending.resolve({
      id: 'doc-1',
      revision: 1,
      updatedAt: '2026-01-01T00:00:00Z',
    })
    await saving
    await flushing

    expect(flushed).toBe(true)
    expect(autoSave.isDirty.value).toBe(false)
    expect(autoSave.status.value).toBe('saved')
  })

  it('ignores a save that resolves after the document switched', async () => {
    const pending = deferred<{ id: string; revision: number; updatedAt: string }>()
    updateDocument.mockReturnValueOnce(pending.promise)
    const { documentId, baseRevision, autoSave, onSaved } = setup()

    autoSave.markDirty()
    const saving = autoSave.saveNow()

    autoSave.resetForDocument()
    documentId.value = 'doc-2'
    baseRevision.value = 10

    pending.resolve({
      id: 'doc-1',
      revision: 99,
      updatedAt: '2026-01-01T00:00:00Z',
    })
    await saving

    expect(onSaved).not.toHaveBeenCalled()
    expect(baseRevision.value).toBe(10)
    expect(autoSave.isDirty.value).toBe(false)
    expect(autoSave.status.value).toBe('idle')
  })

  it('saves again when content changes while a save is in flight', async () => {
    const first = deferred<{ id: string; revision: number; updatedAt: string }>()
    const second = deferred<{ id: string; revision: number; updatedAt: string }>()
    updateDocument
      .mockReturnValueOnce(first.promise)
      .mockReturnValueOnce(second.promise)
    const { autoSave, onSaved } = setup()

    autoSave.markDirty()
    const saving = autoSave.saveNow()

    autoSave.markDirty()
    first.resolve({
      id: 'doc-1',
      revision: 1,
      updatedAt: '2026-01-01T00:00:01Z',
    })

    await vi.waitFor(() => {
      expect(updateDocument).toHaveBeenCalledTimes(2)
    })

    second.resolve({
      id: 'doc-1',
      revision: 2,
      updatedAt: '2026-01-01T00:00:02Z',
    })
    await saving

    expect(autoSave.isDirty.value).toBe(false)
    expect(autoSave.status.value).toBe('saved')
    expect(onSaved).toHaveBeenCalledTimes(2)
  })
})
