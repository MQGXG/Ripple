import { nextTick, onMounted, onUnmounted } from 'vue'
import { getCurrentWindow } from '@/platform/window'
import { isTauriRuntime } from '../services/readerWindows'
import type { ReaderPreferences } from '../services/readerPreferences'

interface ReaderLifecycleOptions {
  bookId: { readonly value: string }
  companion: boolean
  preferences: { readonly value: ReaderPreferences }
  openReader: () => Promise<void>
  loadBackground: (bookId: string) => Promise<void>
  syncFullscreen: () => Promise<void>
  restoreAndTrackBounds: () => Promise<void>
  applyCompanionFlags: () => void | Promise<void>
  scheduleChromeHide: (delay?: number) => void
  onFullscreenChange: () => void
  onReadingVisibilityChange: () => void
  markPointerActive: () => void
  resetCursorIdle: () => void
  pauseAutoScrollOnInteraction: () => void
  clampRuler: () => void
  handleRulerWheel: (element: HTMLElement, event: WheelEvent) => boolean
  centerRuler: () => void
  setWheelInterceptor: (handler: ((event: WheelEvent) => boolean) | null) => void
  scrollElement: () => HTMLElement | null
  cleanup: () => void
  resetReaderStore: () => void
  stopReadingSession: () => void
  resetRulerWheelState: () => void
  resetTextWheel: () => void
  clearRsvpTimer: () => void
  flushProgress: () => void | Promise<void>
  destroyEngine: () => void
}

/**
 * 阅读器挂载与卸载：初始化、监听注册、滚轮拦截和清理顺序。
 */
export function useReaderLifecycle(options: ReaderLifecycleOptions) {
  const {
    bookId,
    companion,
    preferences,
    openReader,
    loadBackground,
    syncFullscreen,
    restoreAndTrackBounds,
    applyCompanionFlags,
    scheduleChromeHide,
    onFullscreenChange,
    onReadingVisibilityChange,
    markPointerActive,
    resetCursorIdle,
    pauseAutoScrollOnInteraction,
    clampRuler,
    handleRulerWheel,
    centerRuler,
    setWheelInterceptor,
    scrollElement,
    cleanup,
    resetReaderStore,
    stopReadingSession,
    resetRulerWheelState,
    resetTextWheel,
    clearRsvpTimer,
    flushProgress,
    destroyEngine,
  } = options

  onMounted(() => {
    void openReader()
    void loadBackground(bookId.value)
    void syncFullscreen()

    void restoreAndTrackBounds()
    void applyCompanionFlags()

    if (!companion && !preferences.value.chromePinned) {
      scheduleChromeHide(3000)
    }

    document.addEventListener('fullscreenchange', onFullscreenChange)
    document.addEventListener('visibilitychange', onReadingVisibilityChange)
    window.addEventListener('ripple-reader-pointermove', markPointerActive)
    window.addEventListener('ripple-reader-pointerleave', resetCursorIdle)
    window.addEventListener('ripple-reader-pointerdown', pauseAutoScrollOnInteraction)
    window.addEventListener('ripple-reader-wheel', pauseAutoScrollOnInteraction)
    window.addEventListener('resize', clampRuler)

    setWheelInterceptor((event) => {
      if (!preferences.value.readingRuler || preferences.value.readerFlow !== 'scrolled') {
        return false
      }

      const element = scrollElement()

      return element ? handleRulerWheel(element, event) : false
    })

    if (preferences.value.readingRuler) void nextTick(centerRuler)
  })

  onUnmounted(() => {
    cleanup()
    resetTextWheel()
    clearRsvpTimer()
    resetReaderStore()
    stopReadingSession()

    document.removeEventListener('fullscreenchange', onFullscreenChange)
    document.removeEventListener('visibilitychange', onReadingVisibilityChange)
    window.removeEventListener('ripple-reader-pointermove', markPointerActive)
    window.removeEventListener('ripple-reader-pointerleave', resetCursorIdle)
    window.removeEventListener('ripple-reader-pointerdown', pauseAutoScrollOnInteraction)
    window.removeEventListener('ripple-reader-wheel', pauseAutoScrollOnInteraction)
    window.removeEventListener('resize', clampRuler)

    setWheelInterceptor(null)
    resetRulerWheelState()

    if (isTauriRuntime()) {
      void getCurrentWindow()
        .setFullscreen(false)
        .catch(() => {})
    } else if (document.fullscreenElement) {
      void document.exitFullscreen().catch(() => {})
    }

    void flushProgress()
    destroyEngine()
  })
}
