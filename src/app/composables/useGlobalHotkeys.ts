import { isRegistered, register, unregister } from '@tauri-apps/plugin-global-shortcut'
import { isTauriRuntime } from '@/features/reader/services/readerWindows'

export const COMPANION_HOTKEY = 'CommandOrControl+Alt+R'

interface GlobalHotkeysOptions {
  enabled: boolean
  onTrigger: () => void
}

/**
 * 应用级全局快捷键。当前只有伴读窗开关，注册失败不影响其余功能。
 */
export function useGlobalHotkeys(options: GlobalHotkeysOptions) {
  let registered = false

  async function registerHotkey(): Promise<void> {
    if (!options.enabled || !isTauriRuntime()) return

    try {
      if (await isRegistered(COMPANION_HOTKEY)) {
        await unregister(COMPANION_HOTKEY)
      }

      await register(COMPANION_HOTKEY, (event) => {
        if (event.state === 'Pressed') options.onTrigger()
      })
      registered = true
    } catch {
      // 注册失败时不影响应用其余功能。
    }
  }

  function unregisterHotkey(): void {
    if (!registered) return

    void unregister(COMPANION_HOTKEY).catch(() => {})
    registered = false
  }

  return { registerHotkey, unregisterHotkey }
}
