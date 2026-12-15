import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import type { ReaderLocation } from '@/features/reader/services/readerAdapter'

const { getProgress, saveProgress } = vi.hoisted(() => ({
  getProgress: vi.fn(),
  saveProgress: vi.fn(),
}))

vi.mock('@/features/reader/services/readingProgress', () => ({
  getReadingProgress: getProgress,
  saveReadingProgress: saveProgress,
}))

import { useReaderProgress } from '@/features/reader/composables/useReaderProgress'

function location(page = 2): ReaderLocation {
  return {
    locator: { type: 'pdf', page },
    percentage: 42,
  }
}

function setup() {
  const applyLocator = vi.fn(async () => {})

  return {
    applyLocator,
    bridge: useReaderProgress({
      bookId: ref('book-1'),
      resolveBookId: () => 'book-1',
      applyLocator,
    }),
  }
}

describe('useReaderProgress', () => {
  beforeEach(() => {
    vi.useFakeTimers()
    getProgress.mockReset()
    saveProgress.mockReset().mockResolvedValue(undefined)
  })

  afterEach(() => {
    vi.useRealTimers()
  })

  it('debounces saves and reports the latest location', async () => {
    const { bridge } = setup()

    bridge.scheduleSave(location(1))
    bridge.scheduleSave(location(3))

    expect(bridge.hasLocation.value).toBe(true)
    expect(bridge.currentLocatorJson()).toBe(JSON.stringify({ type: 'pdf', page: 3 }))

    await vi.advanceTimersByTimeAsync(799)
    expect(saveProgress).not.toHaveBeenCalled()

    await vi.advanceTimersByTimeAsync(1)
    expect(saveProgress).toHaveBeenCalledWith('book-1', JSON.stringify({ type: 'pdf', page: 3 }), 42)
  })

  it('flushes pending progress immediately', async () => {
    const { bridge } = setup()
    bridge.scheduleSave(location())

    await bridge.flushProgress()

    expect(saveProgress).toHaveBeenCalledOnce()
  })

  it('resets location, percentage and pending timer', async () => {
    const { bridge } = setup()
    bridge.scheduleSave(location())
    bridge.percentage.value = 42
    bridge.currentHref.value = 'chapter.xhtml'

    bridge.resetProgress()

    expect(bridge.location.value).toBeNull()
    expect(bridge.hasLocation.value).toBe(false)
    expect(bridge.percentage.value).toBe(0)
    expect(bridge.currentHref.value).toBeNull()
    expect(bridge.currentLocatorJson()).toBeNull()

    await vi.advanceTimersByTimeAsync(800)
    expect(saveProgress).not.toHaveBeenCalled()
  })

  it('restores a stored locator', async () => {
    getProgress.mockResolvedValue({
      locatorJson: JSON.stringify({ type: 'text', chapter: 1, offset: 9 }),
      percentage: 12,
    })
    const { bridge, applyLocator } = setup()

    await bridge.restoreProgress()

    expect(applyLocator).toHaveBeenCalledWith({ type: 'text', chapter: 1, offset: 9 })
  })

  it('ignores missing or invalid stored progress', async () => {
    const { bridge, applyLocator } = setup()

    getProgress.mockResolvedValueOnce(null)
    await bridge.restoreProgress()
    expect(applyLocator).not.toHaveBeenCalled()

    getProgress.mockResolvedValueOnce({ locatorJson: 'not-json', percentage: 0 })
    await bridge.restoreProgress()
    expect(applyLocator).not.toHaveBeenCalled()
  })

  it('swallows save failures', async () => {
    const { bridge } = setup()
    saveProgress.mockRejectedValueOnce(new Error('boom'))

    bridge.scheduleSave(location())
    await bridge.flushProgress()

    await vi.advanceTimersByTimeAsync(0)
    expect(bridge.hasLocation.value).toBe(true)
  })
})
