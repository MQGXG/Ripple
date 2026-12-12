import { ref } from 'vue'
import { getCurrentWindow } from '@/platform/window'
import { toIpcError } from '@/services/ipc/invoke'
import { getSetting, setSetting, SettingsKeys } from '@/services/settings'
import {
  dockReaderWindow,
  isTauriRuntime,
  openCompanionWindow,
  openReaderWindow,
  restoreReaderWindowBounds,
  trackReaderWindowBounds,
} from '../services/readerWindows'
import type { ReaderNoticeFn } from './useReaderNotice'

interface ReaderWindowOptions {
  companion: boolean
  detached: boolean
  bookId: { readonly value: string }
  currentLocatorJson: () => string | null
  flushProgress: () => void
  showNotice: ReaderNoticeFn
  windowBoundsKey: string
}

function loadFlag(key: string, fallback: boolean): boolean {
  try {
    const raw = getSetting(key)
    return raw === null ? fallback : raw === 'true'
  } catch {
    return fallback
  }
}

function saveFlag(key: string, value: boolean): void {
  try {
    setSetting(key, String(value))
  } catch {
    // 偏好持久化失败不影响窗口行为。
  }
}

/**
 * 阅读窗口：伴读窗开关、独立窗与收回、窗口位置跟踪。
 * 现有 readerWindows 服务保持不变，这里只做页面级封装。
 */
export function useReaderWindow(options: ReaderWindowOptions) {
  const { companion, detached, bookId, currentLocatorJson, flushProgress, showNotice } = options
  const alwaysOnTop = ref(loadFlag(SettingsKeys.companionAlwaysOnTop, true))
  const skipTaskbar = ref(loadFlag(SettingsKeys.companionSkipTaskbar, true))
  const dimOnLeave = ref(loadFlag(SettingsKeys.companionDimOnLeave, true))
  const dimmed = ref(false)

  let boundsCleanup: (() => void) | null = null

  async function restoreAndTrackBounds(): Promise<void> {
    if (!detached) return

    await restoreReaderWindowBounds(options.windowBoundsKey)
    boundsCleanup = trackReaderWindowBounds(options.windowBoundsKey)
  }

  function applyCompanionFlags(): void {
    if (!companion) return

    void getCurrentWindow().setAlwaysOnTop(alwaysOnTop.value).catch(() => {})
    void getCurrentWindow().setSkipTaskbar(skipTaskbar.value).catch(() => {})
  }

  function cleanup(): void {
    boundsCleanup?.()
    boundsCleanup = null
  }

  async function openDetached(): Promise<void> {
    if (!isTauriRuntime()) return

    try {
      await openReaderWindow(bookId.value, currentLocatorJson())
    } catch (cause) {
      showNotice(toIpcError(cause).message, 'error')
    }
  }

  async function openCompanion(): Promise<void> {
    if (!isTauriRuntime()) return

    try {
      await openCompanionWindow(bookId.value, currentLocatorJson())
    } catch (cause) {
      showNotice(toIpcError(cause).message, 'error')
    }
  }

  function toggleAlwaysOnTop(): void {
    if (!companion) return

    alwaysOnTop.value = !alwaysOnTop.value
    saveFlag(SettingsKeys.companionAlwaysOnTop, alwaysOnTop.value)
    void getCurrentWindow()
      .setAlwaysOnTop(alwaysOnTop.value)
      .catch(() => {})
  }

  function toggleSkipTaskbar(): void {
    if (!companion) return

    skipTaskbar.value = !skipTaskbar.value
    saveFlag(SettingsKeys.companionSkipTaskbar, skipTaskbar.value)
    void getCurrentWindow()
      .setSkipTaskbar(skipTaskbar.value)
      .catch(() => {})
  }

  function toggleDimOnLeave(): void {
    dimOnLeave.value = !dimOnLeave.value
    saveFlag(SettingsKeys.companionDimOnLeave, dimOnLeave.value)

    if (!dimOnLeave.value) dimmed.value = false
  }

  function onHeaderPointerDown(event: PointerEvent): void {
    if (!companion) return

    const target = event.target as Element | null

    if (target?.closest('button, a, input, textarea, select, [data-no-drag]')) return

    void getCurrentWindow()
      .startDragging()
      .catch(() => {})
  }

  async function dockToMain(): Promise<void> {
    if (!isTauriRuntime()) return

    flushProgress()

    try {
      await dockReaderWindow(bookId.value, currentLocatorJson())
    } catch (cause) {
      showNotice(toIpcError(cause).message, 'error')
    }
  }

  return {
    alwaysOnTop,
    skipTaskbar,
    dimOnLeave,
    dimmed,
    restoreAndTrackBounds,
    applyCompanionFlags,
    cleanup,
    openDetached,
    openCompanion,
    toggleAlwaysOnTop,
    toggleSkipTaskbar,
    toggleDimOnLeave,
    onHeaderPointerDown,
    dockToMain,
  }
}
