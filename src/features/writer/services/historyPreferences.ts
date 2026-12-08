import { getSetting, setSetting, SettingsKeys } from '@/services/settings'

export interface HistoryPreferences {
  autoSnapshotMinutes: number
  autoRetention: number
  manualRetention: number
  maxBytes: number
}

export const DEFAULT_HISTORY_PREFERENCES: HistoryPreferences = {
  autoSnapshotMinutes: 10,
  autoRetention: 20,
  manualRetention: 50,
  maxBytes: 200 * 1024 * 1024,
}

const MB = 1024 * 1024

/** 自动快照间隔（分钟），与后端 `HistorySettings` 的允许区间一致。 */
export const SNAPSHOT_INTERVAL_OPTIONS = [1, 5, 10, 30, 60] as const
/** 每章自动版本保留数。 */
export const AUTO_RETENTION_OPTIONS = [20, 100, 500, 1000] as const
/** 每章手动/恢复版本保留数。 */
export const MANUAL_RETENTION_OPTIONS = [50, 100, 500] as const
/** 历史版本容量上限。 */
export const MAX_BYTES_OPTIONS = [
  { value: 50 * MB, label: '50 MB' },
  { value: 100 * MB, label: '100 MB' },
  { value: 200 * MB, label: '200 MB' },
  { value: 500 * MB, label: '500 MB' },
  { value: 1024 * MB, label: '1 GB' },
] as const

const MIN_MAX_BYTES = MB
const MAX_MAX_BYTES = 10 * 1024 * MB

export function normalizeHistoryPreferences(raw: unknown): HistoryPreferences {
  const value = raw && typeof raw === 'object' ? (raw as Record<string, unknown>) : {}

  const interval = readNumber(value.autoSnapshotMinutes, 10)
  const autoRetention = readNumber(value.autoRetention, 20)
  const manualRetention = readNumber(value.manualRetention, 50)
  const maxBytes = readNumber(value.maxBytes, DEFAULT_HISTORY_PREFERENCES.maxBytes)

  return {
    autoSnapshotMinutes: clamp(Math.round(interval), 1, 1440),
    autoRetention: clamp(Math.round(autoRetention), 1, 5000),
    manualRetention: clamp(Math.round(manualRetention), 1, 5000),
    maxBytes: clamp(Math.round(maxBytes), MIN_MAX_BYTES, MAX_MAX_BYTES),
  }
}

export function loadHistoryPreferences(): HistoryPreferences {
  const raw = getSetting(SettingsKeys.history)

  if (!raw) {
    return normalizeHistoryPreferences({})
  }

  try {
    return normalizeHistoryPreferences(JSON.parse(raw))
  } catch {
    return normalizeHistoryPreferences({})
  }
}

export function saveHistoryPreferences(preferences: HistoryPreferences): void {
  setSetting(SettingsKeys.history, JSON.stringify(preferences))
}

function readNumber(value: unknown, fallback: number): number {
  return typeof value === 'number' && Number.isFinite(value) ? value : fallback
}

function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value))
}
