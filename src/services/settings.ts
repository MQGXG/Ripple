import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { SettingsValuesSchema } from '@/services/ipc/schemas'

/**
 * 前端设置键。数据库统一使用 `ui.` 前缀，浏览器回退模式直接读写 localStorage。
 */
export const SettingsKeys = {
  appearance: 'ui.appearance',
  readerPreferences: 'ui.reader.preferences',
  readerChapterRules: 'ui.reader.chapterRules',
  companionAlwaysOnTop: 'ui.reader.companion.alwaysOnTop',
  companionSkipTaskbar: 'ui.reader.companion.skipTaskbar',
  companionDimOnLeave: 'ui.reader.companion.dimOnLeave',
  writerTypography: 'ui.writer.typography',
  writerSidebarFolds: 'ui.writer.sidebarFolds',
  writerView: 'ui.writer.view',
  writerFeedback: 'ui.writer.feedback',
  writerDailyGoal: 'ui.writer.dailyGoal',
  writerSensitiveWords: 'ui.writer.sensitiveWords',
  writerLastDocument: 'ui.writer.lastDocuments',
  backup: 'ui.backup',
  history: 'ui.history',
} as const

const FLUSH_DELAY_MS = 250

const cache = new Map<string, string>()
const pending = new Map<string, string>()
let flushTimer: ReturnType<typeof setTimeout> | null = null
let initPromise: Promise<void> | null = null
// 仅在成功读取后端设置后才允许回写，避免后端异常时用默认值覆盖用户数据。
let persistEnabled = false

function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

function safeReadLocal(key: string): string | null {
  if (typeof localStorage === 'undefined') return null
  try {
    return localStorage.getItem(key)
  } catch {
    return null
  }
}

function safeWriteLocal(key: string, value: string): void {
  if (typeof localStorage === 'undefined') return
  try {
    localStorage.setItem(key, value)
  } catch {
    // 浏览器回退模式下写入失败不阻断使用。
  }
}

/**
 * 启动时加载一次设置。Tauri 环境从 SQLite 读取；
 * 浏览器回退环境使用 localStorage，便于 `pnpm dev` 调试。
 */
export async function initializeSettings(): Promise<void> {
  if (!initPromise) {
    initPromise = loadSettings()
  }

  return initPromise
}

async function loadSettings(): Promise<void> {
  let stored: Record<string, string> = {}

  if (isTauriRuntime()) {
    try {
      const raw = await invokeCommand<unknown>(Commands.settingsGetAll)
      stored = SettingsValuesSchema.parse(raw).values
      persistEnabled = true
    } catch {
      // 后端暂不可用时使用默认设置，不阻塞界面启动，同时禁止回写以免覆盖已有数据。
      stored = {}
      persistEnabled = false
    }
  } else {
    // 浏览器回退模式：直接读取 ui.* 键。
    for (const key of Object.values(SettingsKeys)) {
      const storedValue = safeReadLocal(key)
      if (storedValue !== null) cache.set(key, storedValue)
    }
    persistEnabled = true
  }

  for (const [key, value] of Object.entries(stored)) {
    cache.set(key, value)
  }

  // 退出或切到后台时尽量把待写设置刷入数据库。
  if (typeof window !== 'undefined') {
    window.addEventListener('pagehide', () => {
      void flushSettings()
    })
    document.addEventListener('visibilitychange', () => {
      if (document.visibilityState === 'hidden') void flushSettings()
    })
  }
}

export function getSetting(key: string): string | null {
  return cache.get(key) ?? null
}

/** 设置是否已成功加载并允许回写。 */
export function isSettingsPersistEnabled(): boolean {
  return persistEnabled
}

/**
 * 写入设置：内存缓存立即更新，Tauri 下延迟合并写库，浏览器回退写 localStorage。
 */
export function setSetting(key: string, valueJson: string): void {
  cache.set(key, valueJson)

  if (!persistEnabled) return

  if (!isTauriRuntime()) {
    safeWriteLocal(key, valueJson)
    return
  }

  pending.set(key, valueJson)
  if (flushTimer !== null) clearTimeout(flushTimer)
  flushTimer = setTimeout(() => {
    flushTimer = null
    void flushSettings()
  }, FLUSH_DELAY_MS)
}

/** 立即写入所有待保存设置。 */
export async function flushSettings(): Promise<void> {
  if (flushTimer !== null) {
    clearTimeout(flushTimer)
    flushTimer = null
  }

  const entries = [...pending.entries()]
  pending.clear()

  for (const [key, valueJson] of entries) {
    try {
      await invokeCommand(Commands.settingsSet, { key, valueJson })
    } catch {
      // 写入失败不阻塞界面；下一次设置变化会重新写入。
    }
  }
}
