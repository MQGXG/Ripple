import { getSetting, setSetting, SettingsKeys } from '@/services/settings'

export interface BackupPreferences {
  enabled: boolean
  directory: string
  intervalMinutes: number
  retention: number
  lastBackupAt: string | null
  chapterSnapshotsEnabled: boolean
  chapterSnapshotIntervalMinutes: number
  chapterSnapshotRetention: number
}

export const DEFAULT_BACKUP_INTERVAL_MINUTES = 10
export const DEFAULT_BACKUP_RETENTION = 10

export function normalizeBackupPreferences(
  raw: unknown,
  fallbackDirectory: string,
): BackupPreferences {
  const value =
    raw && typeof raw === 'object' ? (raw as Record<string, unknown>) : {}

  const directory =
    typeof value.directory === 'string' && value.directory.trim()
      ? value.directory.trim()
      : fallbackDirectory

  const interval =
    typeof value.intervalMinutes === 'number' && Number.isFinite(value.intervalMinutes)
      ? Math.round(value.intervalMinutes)
      : DEFAULT_BACKUP_INTERVAL_MINUTES

  const retention =
    typeof value.retention === 'number' && Number.isFinite(value.retention)
      ? Math.round(value.retention)
      : DEFAULT_BACKUP_RETENTION

  const snapshotInterval =
    typeof value.chapterSnapshotIntervalMinutes === 'number' &&
    Number.isFinite(value.chapterSnapshotIntervalMinutes)
      ? Math.round(value.chapterSnapshotIntervalMinutes)
      : DEFAULT_BACKUP_INTERVAL_MINUTES

  const snapshotRetention =
    typeof value.chapterSnapshotRetention === 'number' &&
    Number.isFinite(value.chapterSnapshotRetention)
      ? Math.round(value.chapterSnapshotRetention)
      : 20

  return {
    enabled: typeof value.enabled === 'boolean' ? value.enabled : false,
    directory,
    intervalMinutes: Math.min(1440, Math.max(5, interval)),
    retention: Math.min(100, Math.max(1, retention)),
    lastBackupAt:
      typeof value.lastBackupAt === 'string' && value.lastBackupAt
        ? value.lastBackupAt
        : null,
    chapterSnapshotsEnabled:
      typeof value.chapterSnapshotsEnabled === 'boolean'
        ? value.chapterSnapshotsEnabled
        : true,
    chapterSnapshotIntervalMinutes: Math.min(1440, Math.max(1, snapshotInterval)),
    chapterSnapshotRetention: Math.min(100, Math.max(1, snapshotRetention)),
  }
}

export function loadBackupPreferences(fallbackDirectory: string): BackupPreferences {
  const raw = getSetting(SettingsKeys.backup)

  if (!raw) {
    return normalizeBackupPreferences({}, fallbackDirectory)
  }

  try {
    return normalizeBackupPreferences(JSON.parse(raw), fallbackDirectory)
  } catch {
    return normalizeBackupPreferences({}, fallbackDirectory)
  }
}

export function saveBackupPreferences(preferences: BackupPreferences): void {
  setSetting(SettingsKeys.backup, JSON.stringify(preferences))
}

export function loadChapterSnapshotPreferences(): {
  enabled: boolean
  intervalMinutes: number
  retention: number
} {
  const preferences = loadBackupPreferences('')

  return {
    enabled: preferences.chapterSnapshotsEnabled,
    intervalMinutes: preferences.chapterSnapshotIntervalMinutes,
    retention: preferences.chapterSnapshotRetention,
  }
}
