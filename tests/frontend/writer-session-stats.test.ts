import { afterAll, afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const { record } = vi.hoisted(() => ({ record: vi.fn() }))

vi.mock('@/features/stats/services/stats', () => ({
  recordWritingSession: record,
}))

import { useWriterSessionStats } from '@/features/writer/composables/useWriterSessionStats'

const originalVisibility = Object.getOwnPropertyDescriptor(Document.prototype, 'visibilityState')
let visibility: DocumentVisibilityState = 'visible'

function setVisibility(next: DocumentVisibilityState) {
  visibility = next
}

describe('useWriterSessionStats', () => {
  beforeEach(() => {
    vi.useFakeTimers()
    vi.setSystemTime(new Date('2026-01-01T00:00:00Z'))
    visibility = 'visible'
    Object.defineProperty(document, 'visibilityState', {
      configurable: true,
      get: () => visibility,
    })
    record.mockReset()
    record.mockResolvedValue(undefined)
  })

  afterEach(() => {
    vi.useRealTimers()
  })

  afterAll(() => {
    if (originalVisibility) {
      Object.defineProperty(Document.prototype, 'visibilityState', originalVisibility)
    } else {
      delete (document as unknown as Record<string, unknown>).visibilityState
    }
  })

  it('records active writing time and net new characters', () => {
    const stats = useWriterSessionStats()
    stats.begin('doc-1', 100)

    vi.advanceTimersByTime(6000)
    stats.setWordCount(130)
    stats.flush()

    expect(record).toHaveBeenCalledWith({
      documentId: 'doc-1',
      startedAt: '2026-01-01T00:00:00.000Z',
      endedAt: '2026-01-01T00:00:06.000Z',
      durationSeconds: 6,
      charactersWritten: 30,
    })
  })

  it('writes a session on the heartbeat interval', () => {
    const stats = useWriterSessionStats()
    stats.begin('doc-1', 100)

    vi.advanceTimersByTime(30000)
    stats.setWordCount(140)
    vi.advanceTimersByTime(30000)

    expect(record).toHaveBeenCalledTimes(1)
    expect(record).toHaveBeenCalledWith(
      expect.objectContaining({
        documentId: 'doc-1',
        durationSeconds: 30,
        charactersWritten: 40,
      }),
    )
  })

  it('ignores idle gaps and hidden windows', () => {
    const stats = useWriterSessionStats()
    stats.begin('doc-1', 100)

    vi.advanceTimersByTime(180000)
    stats.setWordCount(150)
    stats.flush()
    expect(record).not.toHaveBeenCalled()

    setVisibility('hidden')
    vi.advanceTimersByTime(6000)
    stats.setWordCount(160)
    stats.flush()
    expect(record).not.toHaveBeenCalled()
  })

  it('flushes the previous document when switching', () => {
    const stats = useWriterSessionStats()
    stats.begin('doc-1', 100)
    vi.advanceTimersByTime(6000)
    stats.setWordCount(110)

    stats.begin('doc-2', 200)

    expect(record).toHaveBeenCalledWith(
      expect.objectContaining({
        documentId: 'doc-1',
        durationSeconds: 6,
        charactersWritten: 10,
      }),
    )
    stats.stop()
  })

  it('exposes a live snapshot for the daily goal card', () => {
    const stats = useWriterSessionStats()
    stats.begin('doc-1', 100)

    vi.advanceTimersByTime(6000)
    stats.setWordCount(130)
    expect(stats.snapshot()).toEqual({ words: 30, focusSeconds: 6, idleSeconds: 0 })

    vi.advanceTimersByTime(4000)
    expect(stats.snapshot()).toEqual({ words: 30, focusSeconds: 6, idleSeconds: 4 })

    stats.stop()
    expect(stats.snapshot()).toEqual({ words: 0, focusSeconds: 0, idleSeconds: 0 })
  })
})
