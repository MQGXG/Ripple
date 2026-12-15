import { emitTo, listen, type UnlistenFn } from '@/platform/events'
import { getCurrentWindow } from '@/platform/window'
import { WebviewWindow } from '@/platform/window'
import type { Router } from 'vue-router'
import {
  COMPANION_CLOSE_REQUEST_EVENT,
  COMPANION_WINDOW_LABEL,
  isCompanionWindow,
  isDetachedReaderWindow,
  isTauriRuntime,
  openCompanionWindow,
} from '@/features/reader/services/readerWindows'
import { getRecentBooks } from '@/features/reader/services/readingProgress'

const CLOSE_POLL_INTERVAL_MS = 25
const CLOSE_POLL_MAX_ATTEMPTS = 20

interface CompanionWindowOptions {
  router: Router
}

interface ReaderNavigationPayload {
  bookId?: string
  locatorJson?: string | null
}

/**
 * 伴读窗与独立窗的跨窗口联动：快捷键打开/关闭伴读窗、伴读导航、收回主窗。
 * 关闭伴读窗时先让伴读窗落盘进度，再销毁窗口，不保留隐藏的 WebView2。
 */
export function useCompanionWindow(options: CompanionWindowOptions) {
  const { router } = options
  const companion = isCompanionWindow()
  const detached = isDetachedReaderWindow()

  let unlistenDocked: UnlistenFn | null = null
  let unlistenCompanion: UnlistenFn | null = null

  async function closeCompanion(companionWindow: WebviewWindow): Promise<void> {
    try {
      await emitTo(COMPANION_WINDOW_LABEL, COMPANION_CLOSE_REQUEST_EVENT, {})
    } catch {
      // 伴读窗可能已销毁或事件监听尚未就绪，交给下面的轮询与兜底关闭处理。
    }

    // 等待伴读窗保存进度并自行销毁；超时则直接关闭，避免保留隐藏 WebView。
    for (let attempt = 0; attempt < CLOSE_POLL_MAX_ATTEMPTS; attempt += 1) {
      await new Promise<void>((resolve) => window.setTimeout(resolve, CLOSE_POLL_INTERVAL_MS))
      const remaining = await WebviewWindow.getByLabel(COMPANION_WINDOW_LABEL).catch(() => null)

      if (!remaining) return
    }

    await companionWindow.close().catch(() => {})
  }

  async function toggle(): Promise<void> {
    try {
      const companionWindow = await WebviewWindow.getByLabel(COMPANION_WINDOW_LABEL)

      if (companionWindow) {
        await closeCompanion(companionWindow)
        return
      }

      const route = router.currentRoute.value
      let bookId = route.name === 'reader' ? String(route.params.id ?? '') : ''

      if (!bookId) {
        const recent = await getRecentBooks(1)
        bookId = recent[0]?.bookId ?? ''
      }

      if (bookId) await openCompanionWindow(bookId)
    } catch {
      // 全局快捷键失败不阻断应用。
    }
  }

  async function start(): Promise<void> {
    if (!isTauriRuntime()) return

    if (companion) {
      unlistenCompanion = await listen<ReaderNavigationPayload>(
        'reader-companion-navigate',
        async (event) => {
          const bookId = event.payload?.bookId

          if (!bookId) return

          const query = {
            detached: '1',
            companion: '1',
            ...(event.payload?.locatorJson ? { locator: event.payload.locatorJson } : {}),
          }
          await router.push({ name: 'reader', params: { id: bookId }, query })
        },
      )
      return
    }

    if (detached) return

    unlistenDocked = await listen<ReaderNavigationPayload>(
      'reader-window-docked',
      async (event) => {
        const bookId = event.payload?.bookId

        if (!bookId) return

        const current = getCurrentWindow()
        await current.unminimize().catch(() => {})
        await current.show().catch(() => {})
        await current.setFocus().catch(() => {})

        const query = event.payload?.locatorJson ? { locator: event.payload.locatorJson } : {}
        await router.push({ name: 'reader', params: { id: bookId }, query })
      },
    )
  }

  function cleanup(): void {
    unlistenDocked?.()
    unlistenDocked = null
    unlistenCompanion?.()
    unlistenCompanion = null
  }

  return { companion, detached, toggle, start, cleanup }
}
