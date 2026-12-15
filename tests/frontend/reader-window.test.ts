import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'

const mocks = vi.hoisted(() => ({
  getSetting: vi.fn(),
  setSetting: vi.fn(),
  openReaderWindow: vi.fn(),
  openCompanionWindow: vi.fn(),
  dockReaderWindow: vi.fn(),
  restoreBounds: vi.fn(),
  trackBounds: vi.fn(),
  isTauriRuntime: vi.fn(),
  listen: vi.fn(),
  currentWindow: {
    setAlwaysOnTop: vi.fn(),
    setSkipTaskbar: vi.fn(),
    startDragging: vi.fn(),
    close: vi.fn(),
  },
}))

vi.mock('@/services/settings', () => ({
  getSetting: mocks.getSetting,
  setSetting: mocks.setSetting,
  SettingsKeys: {
    companionAlwaysOnTop: 'ui.reader.companion.alwaysOnTop',
    companionSkipTaskbar: 'ui.reader.companion.skipTaskbar',
    companionDimOnLeave: 'ui.reader.companion.dimOnLeave',
  },
}))

vi.mock('@/features/reader/services/readerWindows', () => ({
  COMPANION_CLOSE_REQUEST_EVENT: 'reader-companion-close-request',
  openReaderWindow: mocks.openReaderWindow,
  openCompanionWindow: mocks.openCompanionWindow,
  dockReaderWindow: mocks.dockReaderWindow,
  restoreReaderWindowBounds: mocks.restoreBounds,
  trackReaderWindowBounds: mocks.trackBounds,
  isTauriRuntime: mocks.isTauriRuntime,
}))

vi.mock('@/platform/events', () => ({
  listen: mocks.listen,
}))

vi.mock('@tauri-apps/api/window', () => ({
  getCurrentWindow: () => mocks.currentWindow,
}))

import { useReaderWindow } from '@/features/reader/composables/useReaderWindow'

function setup(options: { companion?: boolean; detached?: boolean } = {}) {
  const showNotice = vi.fn()
  const flushProgress = vi.fn()

  return {
    showNotice,
    flushProgress,
    bridge: useReaderWindow({
      companion: options.companion ?? false,
      detached: options.detached ?? false,
      bookId: ref('book-1'),
      currentLocatorJson: () => '{"type":"pdf","page":2}',
      flushProgress,
      showNotice,
      windowBoundsKey: 'book-1',
    }),
  }
}

describe('useReaderWindow', () => {
  beforeEach(() => {
    mocks.getSetting.mockReset().mockReturnValue(null)
    mocks.setSetting.mockReset()
    mocks.openReaderWindow.mockReset().mockResolvedValue(undefined)
    mocks.openCompanionWindow.mockReset().mockResolvedValue(undefined)
    mocks.dockReaderWindow.mockReset().mockResolvedValue(undefined)
    mocks.restoreBounds.mockReset().mockResolvedValue(undefined)
    mocks.trackBounds.mockReset().mockReturnValue(() => {})
    mocks.isTauriRuntime.mockReset().mockReturnValue(true)
    mocks.listen.mockReset().mockResolvedValue(vi.fn())
    for (const fn of Object.values(mocks.currentWindow)) fn.mockReset().mockResolvedValue(undefined)
  })

  it('loads companion flags with defaults', () => {
    const { bridge } = setup({ companion: true })

    expect(bridge.alwaysOnTop.value).toBe(true)
    expect(bridge.skipTaskbar.value).toBe(true)
    expect(bridge.dimOnLeave.value).toBe(true)
  })

  it('toggles companion flags and persists them', () => {
    const { bridge } = setup({ companion: true })

    bridge.toggleAlwaysOnTop()
    expect(bridge.alwaysOnTop.value).toBe(false)
    expect(mocks.setSetting).toHaveBeenCalledWith('ui.reader.companion.alwaysOnTop', 'false')
    expect(mocks.currentWindow.setAlwaysOnTop).toHaveBeenCalledWith(false)

    bridge.toggleSkipTaskbar()
    expect(mocks.currentWindow.setSkipTaskbar).toHaveBeenCalledWith(false)

    bridge.dimmed.value = true
    bridge.toggleDimOnLeave()
    expect(bridge.dimOnLeave.value).toBe(false)
    expect(bridge.dimmed.value).toBe(false)
  })

  it('ignores companion toggles outside companion windows', () => {
    const { bridge } = setup()

    bridge.toggleAlwaysOnTop()
    bridge.toggleSkipTaskbar()

    expect(bridge.alwaysOnTop.value).toBe(true)
    expect(mocks.currentWindow.setAlwaysOnTop).not.toHaveBeenCalled()
  })

  it('opens detached and companion windows with the current locator', async () => {
    const { bridge } = setup()

    await bridge.openDetached()
    expect(mocks.openReaderWindow).toHaveBeenCalledWith('book-1', '{"type":"pdf","page":2}')

    await bridge.openCompanion()
    expect(mocks.openCompanionWindow).toHaveBeenCalledWith('book-1', '{"type":"pdf","page":2}')
  })

  it('reports window open failures', async () => {
    const { bridge, showNotice } = setup()
    mocks.openReaderWindow.mockRejectedValueOnce({ code: 'SYSTEM_IO_ERROR', message: '打开失败' })

    await bridge.openDetached()

    expect(showNotice).toHaveBeenCalledWith('打开失败', 'error')
  })

  it('flushes progress before docking', async () => {
    const { bridge, flushProgress } = setup()

    await bridge.dockToMain()

    expect(flushProgress).toHaveBeenCalledOnce()
    expect(mocks.dockReaderWindow).toHaveBeenCalledWith('book-1', '{"type":"pdf","page":2}')
  })

  it('flushes progress and closes the companion window on close request', async () => {
    const { bridge, flushProgress } = setup({ companion: true })
    flushProgress.mockResolvedValue(undefined)

    await bridge.applyCompanionFlags()
    const handler = mocks.listen.mock.calls[0]?.[1] as (() => void) | undefined
    expect(mocks.listen).toHaveBeenCalledWith('reader-companion-close-request', expect.any(Function))
    expect(handler).toBeDefined()

    handler?.()

    expect(flushProgress).toHaveBeenCalledOnce()
    await vi.waitFor(() => expect(mocks.currentWindow.close).toHaveBeenCalledOnce())
  })

  it('unlistens companion close requests during cleanup', async () => {
    const unlisten = vi.fn()
    mocks.listen.mockResolvedValue(unlisten)
    const { bridge } = setup({ companion: true })

    await bridge.applyCompanionFlags()
    expect(mocks.listen).toHaveBeenCalledOnce()
    bridge.cleanup()

    expect(unlisten).toHaveBeenCalledOnce()
  })

  it('restores and tracks bounds only for detached windows', async () => {
    const normal = setup()
    await normal.bridge.restoreAndTrackBounds()
    expect(mocks.restoreBounds).not.toHaveBeenCalled()

    const detached = setup({ detached: true })
    await detached.bridge.restoreAndTrackBounds()
    expect(mocks.restoreBounds).toHaveBeenCalledWith('book-1')
    expect(mocks.trackBounds).toHaveBeenCalledWith('book-1')
  })

  it('cleans up tracked bounds', async () => {
    const cleanup = vi.fn()
    mocks.trackBounds.mockReturnValue(cleanup)
    const { bridge } = setup({ detached: true })
    await bridge.restoreAndTrackBounds()

    bridge.cleanup()

    expect(cleanup).toHaveBeenCalledOnce()
  })
})
