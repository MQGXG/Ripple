import { ref, watch } from 'vue'
import type { ReaderPreferences } from '../services/readerPreferences'

type ReaderMode = 'epub' | 'text' | 'pdf' | null

interface ReaderCursorOptions {
  preferences: { readonly value: ReaderPreferences }
  mode: { readonly value: ReaderMode }
  setEpubCursorHidden: (hidden: boolean) => void
}

const CURSOR_IDLE_DELAY = 1500

/**
 * 鼠标空闲时隐藏光标，仅在自动隐藏开启时生效。
 */
export function useReaderCursor(options: ReaderCursorOptions) {
  const { preferences, mode, setEpubCursorHidden } = options
  const cursorIdle = ref(false)
  let timer: number | null = null

  function reset(): void {
    if (timer !== null) {
      window.clearTimeout(timer)
      timer = null
    }
    cursorIdle.value = false
  }

  function markActive(): void {
    reset()
    if (!preferences.value.autoHideCursor) return

    timer = window.setTimeout(() => {
      timer = null
      cursorIdle.value = true
    }, CURSOR_IDLE_DELAY)
  }

  watch(
    () => preferences.value.autoHideCursor,
    (enabled) => {
      if (enabled) markActive()
      else reset()
    },
  )

  watch(cursorIdle, (hidden) => {
    if (mode.value === 'epub') {
      setEpubCursorHidden(hidden)
    }
  })

  return { cursorIdle, reset, markActive, cleanup: reset }
}
