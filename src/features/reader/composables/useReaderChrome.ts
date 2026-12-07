import { ref } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { isTauriRuntime } from '../services/readerWindows'
import type { ReaderPreferences } from '../services/readerPreferences'

interface ReaderChromeOptions {
  preferences: { readonly value: ReaderPreferences }
  updatePreferences: (patch: Partial<ReaderPreferences>) => void
  hasOpenPanel: () => boolean
}

/**
 * 阅读器顶栏/底栏显隐、固定与全屏切换。
 * 面板是否打开由页面通过 hasOpenPanel 回调提供。
 */
export function useReaderChrome(options: ReaderChromeOptions) {
  const { preferences, updatePreferences, hasOpenPanel } = options
  const visible = ref(true)
  const fullscreen = ref(false)
  let hideTimer: number | null = null

  function clearHideTimer(): void {
    if (hideTimer !== null) {
      window.clearTimeout(hideTimer)
      hideTimer = null
    }
  }

  function hideChrome(): void {
    if (preferences.value.chromePinned || hasOpenPanel()) return
    visible.value = false
  }

  function scheduleHide(delay = 500): void {
    clearHideTimer()

    if (preferences.value.chromePinned) return

    hideTimer = window.setTimeout(() => {
      hideTimer = null
      hideChrome()
    }, delay)
  }

  function revealChrome(autoHideDelay = 0): void {
    clearHideTimer()
    visible.value = true

    if (autoHideDelay > 0) {
      scheduleHide(autoHideDelay)
    }
  }

  function onChromeEnter(): void {
    clearHideTimer()
    visible.value = true
  }

  function onChromeLeave(): void {
    scheduleHide(420)
  }

  function toggleChromePin(): void {
    const next = !preferences.value.chromePinned
    updatePreferences({ chromePinned: next })

    if (next) {
      revealChrome()
    } else {
      scheduleHide(1000)
    }
  }

  async function syncFullscreen(): Promise<void> {
    if (!isTauriRuntime()) {
      fullscreen.value = Boolean(document.fullscreenElement)
      return
    }

    try {
      fullscreen.value = await getCurrentWindow().isFullscreen()
    } catch {
      fullscreen.value = false
    }
  }

  async function toggleFullscreen(): Promise<void> {
    if (isTauriRuntime()) {
      try {
        const next = !fullscreen.value
        await getCurrentWindow().setFullscreen(next)
        fullscreen.value = await getCurrentWindow().isFullscreen()
      } catch {
        fullscreen.value = false
      }
      return
    }

    try {
      if (document.fullscreenElement) {
        await document.exitFullscreen()
      } else {
        await document.documentElement.requestFullscreen()
      }
      fullscreen.value = Boolean(document.fullscreenElement)
    } catch {
      fullscreen.value = false
    }
  }

  function onFullscreenChange(): void {
    if (!isTauriRuntime()) {
      fullscreen.value = Boolean(document.fullscreenElement)
    }
  }

  function cleanup(): void {
    clearHideTimer()
  }

  return {
    visible,
    fullscreen,
    clearHideTimer,
    hideChrome,
    scheduleHide,
    revealChrome,
    onChromeEnter,
    onChromeLeave,
    toggleChromePin,
    syncFullscreen,
    toggleFullscreen,
    onFullscreenChange,
    cleanup,
  }
}
