import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { defaultReaderPreferences } from '@/features/reader/services/readerPreferences'
import type { ReaderPreferences } from '@/features/reader/services/readerPreferences'

const mocks = vi.hoisted(() => ({
  isTauriRuntime: vi.fn(),
  currentWindow: {
    isFullscreen: vi.fn(),
    setFullscreen: vi.fn(),
  },
}))

vi.mock('@/features/reader/services/readerWindows', () => ({
  isTauriRuntime: mocks.isTauriRuntime,
}))

vi.mock('@tauri-apps/api/window', () => ({
  getCurrentWindow: () => mocks.currentWindow,
}))

import { useReaderChrome } from '@/features/reader/composables/useReaderChrome'

function setup(pinned = false, hasPanel = false) {
  const preferences = ref({ ...defaultReaderPreferences, chromePinned: pinned })
  const updatePreferences = vi.fn((patch: Partial<ReaderPreferences>) => {
    Object.assign(preferences.value, patch)
  })

  return {
    preferences,
    updatePreferences,
    bridge: useReaderChrome({
      preferences,
      updatePreferences,
      hasOpenPanel: () => hasPanel,
    }),
  }
}

describe('useReaderChrome', () => {
  beforeEach(() => {
    vi.useFakeTimers()
    mocks.isTauriRuntime.mockReset().mockReturnValue(true)
    mocks.currentWindow.isFullscreen.mockReset().mockResolvedValue(false)
    mocks.currentWindow.setFullscreen.mockReset().mockResolvedValue(undefined)
  })

  afterEach(() => {
    vi.useRealTimers()
  })

  it('hides chrome after the delay when not pinned', () => {
    const { bridge } = setup(false)

    bridge.scheduleHide(200)
    expect(bridge.visible.value).toBe(true)

    vi.advanceTimersByTime(200)
    expect(bridge.visible.value).toBe(false)
  })

  it('keeps chrome visible while pinned or a panel is open', () => {
    const pinned = setup(true)
    pinned.bridge.scheduleHide(100)
    vi.advanceTimersByTime(100)
    expect(pinned.bridge.visible.value).toBe(true)

    const panel = setup(false, true)
    panel.bridge.scheduleHide(100)
    vi.advanceTimersByTime(100)
    expect(panel.bridge.visible.value).toBe(true)
  })

  it('reveals chrome and can auto-hide again', () => {
    const { bridge } = setup(false)
    bridge.scheduleHide(100)
    vi.advanceTimersByTime(100)
    expect(bridge.visible.value).toBe(false)

    bridge.revealChrome(50)
    expect(bridge.visible.value).toBe(true)

    vi.advanceTimersByTime(50)
    expect(bridge.visible.value).toBe(false)
  })

  it('toggles the pinned preference', () => {
    const { bridge, preferences, updatePreferences } = setup(false)

    bridge.toggleChromePin()
    expect(updatePreferences).toHaveBeenCalledWith({ chromePinned: true })
    expect(preferences.value.chromePinned).toBe(true)
    expect(bridge.visible.value).toBe(true)
  })

  it('toggles fullscreen through the tauri window', async () => {
    mocks.currentWindow.isFullscreen.mockResolvedValueOnce(true)
    const { bridge } = setup(false)

    await bridge.toggleFullscreen()

    expect(mocks.currentWindow.setFullscreen).toHaveBeenCalledWith(true)
    expect(bridge.fullscreen.value).toBe(true)
  })

  it('cancels a pending hide on cleanup', () => {
    const { bridge } = setup(false)
    bridge.scheduleHide(100)

    bridge.cleanup()
    vi.advanceTimersByTime(100)

    expect(bridge.visible.value).toBe(true)
  })
})
