import { beforeEach, describe, expect, it, vi } from 'vitest'
import type { Router } from 'vue-router'

const mocks = vi.hoisted(() => ({
  isRegistered: vi.fn(),
  register: vi.fn(),
  unregister: vi.fn(),
  isTauriRuntime: vi.fn(),
  isCompanionWindow: vi.fn(),
  isDetachedReaderWindow: vi.fn(),
  openCompanionWindow: vi.fn(),
  getRecentBooks: vi.fn(),
  getByLabel: vi.fn(),
  currentWindow: {
    unminimize: vi.fn(),
    show: vi.fn(),
    setFocus: vi.fn(),
  },
  listen: vi.fn(),
  emitTo: vi.fn(),
}))

vi.mock('@tauri-apps/plugin-global-shortcut', () => ({
  isRegistered: mocks.isRegistered,
  register: mocks.register,
  unregister: mocks.unregister,
}))

vi.mock('@/features/reader/services/readerWindows', () => ({
  COMPANION_CLOSE_REQUEST_EVENT: 'reader-companion-close-request',
  COMPANION_WINDOW_LABEL: 'reader-companion',
  isTauriRuntime: mocks.isTauriRuntime,
  isCompanionWindow: mocks.isCompanionWindow,
  isDetachedReaderWindow: mocks.isDetachedReaderWindow,
  openCompanionWindow: mocks.openCompanionWindow,
}))

vi.mock('@/features/reader/services/readingProgress', () => ({
  getRecentBooks: mocks.getRecentBooks,
}))

vi.mock('@tauri-apps/api/webviewWindow', () => ({
  WebviewWindow: { getByLabel: mocks.getByLabel },
}))

vi.mock('@tauri-apps/api/event', () => ({
  emitTo: mocks.emitTo,
  listen: mocks.listen,
}))

vi.mock('@tauri-apps/api/window', () => ({
  getCurrentWindow: () => mocks.currentWindow,
}))

import { COMPANION_HOTKEY, useGlobalHotkeys } from '@/app/composables/useGlobalHotkeys'
import { useCompanionWindow } from '@/app/composables/useCompanionWindow'

function routerStub(): Router {
  return {
    currentRoute: { value: { name: 'home', params: {} } },
    push: vi.fn(),
  } as unknown as Router
}

describe('useGlobalHotkeys', () => {
  beforeEach(() => {
    mocks.isRegistered.mockReset().mockResolvedValue(false)
    mocks.register.mockReset().mockResolvedValue(undefined)
    mocks.unregister.mockReset().mockResolvedValue(undefined)
    mocks.isTauriRuntime.mockReset().mockReturnValue(true)
  })

  it('registers the companion hotkey when enabled', async () => {
    const onTrigger = vi.fn()
    const hotkeys = useGlobalHotkeys({ enabled: true, onTrigger })

    await hotkeys.registerHotkey()

    expect(mocks.register).toHaveBeenCalledWith(COMPANION_HOTKEY, expect.any(Function))
    const handler = mocks.register.mock.calls[0]![1] as (event: { state: string }) => void
    handler({ state: 'Pressed' })
    expect(onTrigger).toHaveBeenCalledOnce()
  })

  it('unregisters a stale registration before registering', async () => {
    mocks.isRegistered.mockResolvedValue(true)
    const hotkeys = useGlobalHotkeys({ enabled: true, onTrigger: () => {} })

    await hotkeys.registerHotkey()

    expect(mocks.unregister).toHaveBeenCalledWith(COMPANION_HOTKEY)
    expect(mocks.register).toHaveBeenCalled()
  })

  it('does nothing when disabled', async () => {
    const hotkeys = useGlobalHotkeys({ enabled: false, onTrigger: () => {} })

    await hotkeys.registerHotkey()
    hotkeys.unregisterHotkey()

    expect(mocks.register).not.toHaveBeenCalled()
    expect(mocks.unregister).not.toHaveBeenCalled()
  })
})

describe('useCompanionWindow', () => {
  beforeEach(() => {
    mocks.isTauriRuntime.mockReset().mockReturnValue(true)
    mocks.isCompanionWindow.mockReset().mockReturnValue(false)
    mocks.isDetachedReaderWindow.mockReset().mockReturnValue(false)
    mocks.openCompanionWindow.mockReset().mockResolvedValue(undefined)
    mocks.getRecentBooks.mockReset().mockResolvedValue([])
    mocks.getByLabel.mockReset().mockResolvedValue(null)
    mocks.listen.mockReset().mockResolvedValue(vi.fn())
    mocks.emitTo.mockReset().mockResolvedValue(undefined)
    for (const fn of Object.values(mocks.currentWindow)) fn.mockReset().mockResolvedValue(undefined)
  })

  it('requests closing the companion window and destroys it instead of hiding', async () => {
    const companionWindow = {
      close: vi.fn().mockResolvedValue(undefined),
    }
    mocks.getByLabel.mockResolvedValueOnce(companionWindow).mockResolvedValue(null)
    const bridge = useCompanionWindow({ router: routerStub() })

    await bridge.toggle()

    expect(mocks.emitTo).toHaveBeenCalledWith(
      'reader-companion',
      'reader-companion-close-request',
      {},
    )
    expect(companionWindow.close).not.toHaveBeenCalled()
    expect(mocks.openCompanionWindow).not.toHaveBeenCalled()
  })

  it('falls back to closing the companion window when it does not respond', async () => {
    vi.useFakeTimers()
    try {
      const companionWindow = { close: vi.fn().mockResolvedValue(undefined) }
      mocks.getByLabel.mockResolvedValue(companionWindow)
      const bridge = useCompanionWindow({ router: routerStub() })

      const toggling = bridge.toggle()
      await vi.advanceTimersByTimeAsync(600)
      await toggling

      expect(companionWindow.close).toHaveBeenCalledOnce()
    } finally {
      vi.useRealTimers()
    }
  })

  it('opens a companion window for the current reader book', async () => {
    const router = routerStub()
    ;(router.currentRoute as { value: unknown }).value = {
      name: 'reader',
      params: { id: 'book-1' },
    }
    const bridge = useCompanionWindow({ router })

    await bridge.toggle()

    expect(mocks.openCompanionWindow).toHaveBeenCalledWith('book-1')
  })

  it('falls back to the most recent book', async () => {
    mocks.getRecentBooks.mockResolvedValue([{ bookId: 'book-2' }])
    const bridge = useCompanionWindow({ router: routerStub() })

    await bridge.toggle()

    expect(mocks.openCompanionWindow).toHaveBeenCalledWith('book-2')
  })

  it('listens for companion navigation in companion windows', async () => {
    mocks.isCompanionWindow.mockReturnValue(true)
    const bridge = useCompanionWindow({ router: routerStub() })

    await bridge.start()

    expect(mocks.listen).toHaveBeenCalledWith('reader-companion-navigate', expect.any(Function))
    expect(mocks.listen).not.toHaveBeenCalledWith('reader-window-docked', expect.any(Function))
  })

  it('listens for dock events in the main window', async () => {
    const bridge = useCompanionWindow({ router: routerStub() })

    await bridge.start()

    expect(mocks.listen).toHaveBeenCalledWith('reader-window-docked', expect.any(Function))
  })

  it('skips listeners outside the tauri runtime and cleans up', async () => {
    mocks.isTauriRuntime.mockReturnValue(false)
    const bridge = useCompanionWindow({ router: routerStub() })

    await bridge.start()
    bridge.cleanup()

    expect(mocks.listen).not.toHaveBeenCalled()
  })
})
