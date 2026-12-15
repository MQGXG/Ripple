import { ref } from 'vue'
import { getReadingProgress, saveReadingProgress } from '../services/readingProgress'
import { parseReaderLocator } from '../services/readerUtils'
import type { ReaderLocation, ReaderLocator } from '../services/readerAdapter'

interface ReaderProgressOptions {
  bookId: { readonly value: string }
  resolveBookId: () => string
  applyLocator: (locator: ReaderLocator) => Promise<void>
}

const SAVE_DELAY_MS = 800

/**
 * 阅读进度的恢复、防抖保存与本地定位缓存。
 * 页面只上报阅读位置，具体存储与恢复由这里负责。
 */
export function useReaderProgress(options: ReaderProgressOptions) {
  const { bookId, resolveBookId, applyLocator } = options
  const location = ref<ReaderLocation | null>(null)
  const hasLocation = ref(false)
  const percentage = ref(0)
  const currentHref = ref<string | null>(null)

  let saveTimer: number | null = null

  async function persist(target: ReaderLocation): Promise<void> {
    const id = resolveBookId() || bookId.value

    if (!id) return

    try {
      await saveReadingProgress(id, JSON.stringify(target.locator), target.percentage)
    } catch {
      // 保存失败不打断阅读；下次翻页会再次尝试。
    }
  }

  function scheduleSave(next: ReaderLocation): void {
    location.value = next
    hasLocation.value = true

    if (saveTimer !== null) {
      window.clearTimeout(saveTimer)
    }

    saveTimer = window.setTimeout(() => {
      saveTimer = null

      if (location.value) {
        void persist(location.value)
      }
    }, SAVE_DELAY_MS)
  }

  async function flushProgress(): Promise<void> {
    if (saveTimer !== null) {
      window.clearTimeout(saveTimer)
      saveTimer = null
    }

    if (location.value) {
      await persist(location.value)
    }
  }

  function resetProgress(): void {
    if (saveTimer !== null) {
      window.clearTimeout(saveTimer)
      saveTimer = null
    }

    location.value = null
    hasLocation.value = false
    percentage.value = 0
    currentHref.value = null
  }

  function currentLocatorJson(): string | null {
    return location.value ? JSON.stringify(location.value.locator) : null
  }

  async function restoreProgress(): Promise<void> {
    const stored = await getReadingProgress(bookId.value)
    const locator = stored ? parseReaderLocator(stored.locatorJson) : null

    if (locator) {
      await applyLocator(locator)
    }
  }

  return {
    location,
    hasLocation,
    percentage,
    currentHref,
    scheduleSave,
    flushProgress,
    resetProgress,
    currentLocatorJson,
    restoreProgress,
  }
}
