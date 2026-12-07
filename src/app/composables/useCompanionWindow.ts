import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { WebviewWindow } from '@tauri-apps/api/webviewWindow'
import type { Router } from 'vue-router'
import {
  COMPANION_WINDOW_LABEL,
  isCompanionWindow,
  isDetachedReaderWindow,
  isTauriRuntime,
  openCompanionWindow,
} from '@/features/reader/services/readerWindows'
import { getRecentBooks } from '@/features/reader/services/readingProgress'

interface CompanionWindowOptions {
  router: Router
}

interface ReaderNavigationPayload {
  bookId?: string
  locatorJson?: string | null
}

/**
 * 伴读窗与独立窗的跨窗口联动：快捷键切换、伴读导航、收回主窗。
 */
export function useCompanionWindow(options: CompanionWindowOptions) {
  const { router } = options
  const companion = isCompanionWindow()
  const detached = isDetachedReaderWindow()

  let unlistenDocked: UnlistenFn | null = null
  let unlistenCompanion: UnlistenFn | null = null

  async function toggle(): Promise<void> {
    try {
      const companionWindow = await WebviewWindow.getByLabel(COMPANION_WINDOW_LABEL)

      if (companionWindow) {
        const visible = await companionWindow.isVisible()

        if (visible) {
          await companionWindow.hide()
        } else {
          await companionWindow.show()
          await companionWindow.setFocus()
        }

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
