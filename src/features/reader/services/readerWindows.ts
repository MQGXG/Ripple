import { emitTo } from '@/platform/events'
import {
  PhysicalPosition,
  PhysicalSize,
  availableMonitors,
  getCurrentWindow,
} from '@/platform/window'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { ReaderWindowOpenedSchema } from '@/services/ipc/schemas'

export const MAX_READER_WINDOWS = 3

const READER_WINDOW_PREFIX = 'reader-'
export const COMPANION_WINDOW_LABEL = 'reader-float'
/** 主窗口请求伴读窗落盘进度后自行关闭的事件名。 */
export const COMPANION_CLOSE_REQUEST_EVENT = 'reader-companion-close-request'
const BOUNDS_STORAGE_KEY = 'ripple.reader.windowBounds'
const BOOK_ID_PATTERN = /^[0-9a-zA-Z-]{1,64}$/

export interface ReaderWindowBounds {
  x: number
  y: number
  width: number
  height: number
}

export interface ReaderWindowOpenResult {
  label: string
  created: boolean
}

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

export function readerWindowLabel(bookId: string): string {
  const id = bookId.trim()

  if (!BOOK_ID_PATTERN.test(id)) {
    throw new Error('书籍 ID 无效')
  }

  return `${READER_WINDOW_PREFIX}${id}`
}

export function isDetachedReaderWindow(): boolean {
  if (!isTauriRuntime()) return false

  try {
    return getCurrentWindow().label.startsWith(READER_WINDOW_PREFIX)
  } catch {
    return false
  }
}

export function isCompanionWindow(): boolean {
  if (!isTauriRuntime()) return false

  try {
    return getCurrentWindow().label === COMPANION_WINDOW_LABEL
  } catch {
    return false
  }
}

function isFiniteNumber(value: unknown): value is number {
  return typeof value === 'number' && Number.isFinite(value)
}

/** 校验从本地存储读出的窗口位置，丢弃损坏或越界的数据。 */
export function parseWindowBounds(raw: unknown): Record<string, ReaderWindowBounds> {
  if (!raw || typeof raw !== 'object') return {}

  const result: Record<string, ReaderWindowBounds> = {}

  for (const [bookId, value] of Object.entries(raw as Record<string, unknown>)) {
    if (!BOOK_ID_PATTERN.test(bookId) || !value || typeof value !== 'object') continue

    const bounds = value as Record<string, unknown>

    if (
      isFiniteNumber(bounds.x) &&
      isFiniteNumber(bounds.y) &&
      isFiniteNumber(bounds.width) &&
      isFiniteNumber(bounds.height) &&
      bounds.width >= 200 &&
      bounds.height >= 200
    ) {
      result[bookId] = {
        x: bounds.x,
        y: bounds.y,
        width: bounds.width,
        height: bounds.height,
      }
    }
  }

  return result
}

function loadWindowBounds(): Record<string, ReaderWindowBounds> {
  try {
    const raw = localStorage.getItem(BOUNDS_STORAGE_KEY)
    return raw ? parseWindowBounds(JSON.parse(raw)) : {}
  } catch {
    return {}
  }
}

function saveWindowBounds(bookId: string, bounds: ReaderWindowBounds): void {
  try {
    const all = loadWindowBounds()
    all[bookId] = bounds
    localStorage.setItem(BOUNDS_STORAGE_KEY, JSON.stringify(all))
  } catch {
    // 窗口位置持久化失败不影响阅读。
  }
}

async function isBoundsVisible(bounds: ReaderWindowBounds): Promise<boolean> {
  try {
    const monitors = await availableMonitors()

    return monitors.some(
      (monitor) =>
        bounds.x < monitor.position.x + monitor.size.width &&
        bounds.x + bounds.width > monitor.position.x &&
        bounds.y < monitor.position.y + monitor.size.height &&
        bounds.y + bounds.height > monitor.position.y,
    )
  } catch {
    return false
  }
}

export async function restoreReaderWindowBounds(bookId: string): Promise<void> {
  const bounds = loadWindowBounds()[bookId]

  if (!bounds) return
  if (!(await isBoundsVisible(bounds))) return

  try {
    const current = getCurrentWindow()
    await current.setSize(new PhysicalSize(bounds.width, bounds.height))
    await current.setPosition(new PhysicalPosition(bounds.x, bounds.y))
  } catch {
    // 恢复位置失败时保持默认位置。
  }
}

/** 监听窗口移动/缩放并持久化位置，返回取消监听函数。 */
export function trackReaderWindowBounds(bookId: string): () => void {
  if (!isTauriRuntime()) return () => {}

  const current = getCurrentWindow()
  const unlisteners: Array<() => void> = []
  let timer: number | null = null

  const remember = () => {
    void Promise.all([current.outerPosition(), current.innerSize()])
      .then(([position, size]) => {
        saveWindowBounds(bookId, {
          x: position.x,
          y: position.y,
          width: size.width,
          height: size.height,
        })
      })
      .catch(() => {})
  }

  const schedule = () => {
    if (timer !== null) window.clearTimeout(timer)
    timer = window.setTimeout(() => {
      timer = null
      remember()
    }, 400)
  }

  void current.onMoved(schedule).then((unlisten) => unlisteners.push(unlisten))
  void current.onResized(schedule).then((unlisten) => unlisteners.push(unlisten))

  return () => {
    if (timer !== null) {
      window.clearTimeout(timer)
      timer = null
    }

    for (const unlisten of unlisteners) unlisten()
  }
}

export async function openReaderWindow(
  bookId: string,
  locatorJson?: string | null,
): Promise<ReaderWindowOpenResult> {
  readerWindowLabel(bookId)

  const raw = await invokeCommand<unknown>(Commands.readerWindowOpen, {
    bookId,
    locatorJson: locatorJson ?? null,
    companion: false,
  })
  const opened = ReaderWindowOpenedSchema.parse(raw)

  return { label: opened.label, created: opened.created }
}

export async function openCompanionWindow(
  bookId: string,
  locatorJson?: string | null,
): Promise<ReaderWindowOpenResult> {
  readerWindowLabel(bookId)

  const raw = await invokeCommand<unknown>(Commands.readerWindowOpen, {
    bookId,
    locatorJson: locatorJson ?? null,
    companion: true,
  })
  const opened = ReaderWindowOpenedSchema.parse(raw)

  return { label: opened.label, created: opened.created }
}

/** 收回主窗：通知主窗口跳转，然后关闭当前独立窗。 */
export async function dockReaderWindow(
  bookId: string,
  locatorJson?: string | null,
): Promise<void> {
  try {
    await emitTo('main', 'reader-window-docked', {
      bookId,
      locatorJson: locatorJson ?? null,
    })
  } catch {
    // 主窗口不存在时仍然关闭当前窗口。
  }

  await getCurrentWindow().close()
}
