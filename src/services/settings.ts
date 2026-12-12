import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { SettingsValuesSchema } from '@/services/ipc/schemas'

/**
 * 前端设置键。数据库统一使用 `ui.` 前缀，localStorage 旧键仅用于一次性迁移。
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
  backup: 'ui.backup',
  history: 'ui.history',
} as const

/** 旧 localStorage 键到新设置键的映射，迁移完成后旧键会被删除。 */
const LEGACY_KEYS: ReadonlyArray<{ key: string; legacy: string }> = [
  { key: SettingsKeys.appearance, legacy: 'ripple.appearance' },
  { key: SettingsKeys.readerPreferences, legacy: 'ripple.reader.preferences' },
  { key: SettingsKeys.readerChapterRules, legacy: 'ripple.reader.chapterRules' },
  { key: SettingsKeys.companionAlwaysOnTop, legacy: 'ripple.reader.companion.alwaysOnTop' },
  { key: SettingsKeys.companionSkipTaskbar, legacy: 'ripple.reader.companion.skipTaskbar' },
  { key: SettingsKeys.companionDimOnLeave, legacy: 'ripple.reader.companion.dimOnLeave' },
]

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

function legacyKeyFor(key: string): string | null {
  return LEGACY_KEYS.find((item) => item.key === key)?.legacy ?? null
}

function safeReadLegacy(key: string): string | null {
  if (typeof localStorage === 'undefined') return null
  try {
    return localStorage.getItem(key)
  } catch {
    return null
  }
}

function safeRemoveLegacy(key: string): void {
  if (typeof localStorage === 'undefined') return
  try {
    localStorage.removeItem(key)
  } catch {
    // 旧键删除失败不影响迁移结果。
  }
}

function safeWriteLegacy(key: string, value: string): void {
  if (typeof localStorage === 'undefined') return
  try {
    localStorage.setItem(key, value)
  } catch {
    // 浏览器回退模式下写入失败不阻断使用。
  }
}

function isJsonText(value: string): boolean {
  try {
    JSON.parse(value)
    return true
  } catch {
    return false
  }
}

/**
 * 启动时加载一次设置。Tauri 环境从 SQLite 读取并迁移旧 localStorage；
 * 浏览器回退环境只使用 localStorage，便于 `pnpm dev` 调试。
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
    // 浏览器回退模式：直接读取 ui.* 键；旧 ripple.* 键由 migrateLegacySettings 处理。
    for (const key of Object.values(SettingsKeys)) {
      const storedValue = safeReadLegacy(key)
      if (storedValue !== null) cache.set(key, storedValue)
    }
    persistEnabled = true
  }

  for (const [key, value] of Object.entries(stored)) {
    cache.set(key, value)
  }

  await migrateLegacySettings(stored)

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

/**
 * 幂等迁移：数据库已有值时清理旧键；数据库缺失时先写库成功再删除旧键。
 * 写入失败保留旧键，下次启动重试，避免丢失用户偏好。
 */
async function migrateLegacySettings(stored: Record<string, string>): Promise<void> {
  for (const { key, legacy } of LEGACY_KEYS) {
    const legacyValue = safeReadLegacy(legacy)

    if (stored[key] !== undefined) {
      if (legacyValue !== null) safeRemoveLegacy(legacy)
      continue
    }

    if (legacyValue === null) continue

    if (!isJsonText(legacyValue)) {
      // 旧值损坏时保留原键，避免静默丢弃用户数据。
      continue
    }

    if (!isTauriRuntime()) {
      cache.set(key, legacyValue)
      continue
    }

    try {
      await invokeCommand(Commands.settingsSet, { key, valueJson: legacyValue })
      cache.set(key, legacyValue)
      safeRemoveLegacy(legacy)
    } catch {
      // 保留旧键，下次启动重试。
    }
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
    // 旧键继续写原 localStorage 键；新键没有旧映射时直接写 ui.* 键。
    safeWriteLegacy(legacyKeyFor(key) ?? key, valueJson)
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
