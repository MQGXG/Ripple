import { beforeEach, describe, expect, it, vi } from 'vitest'

const { getSetting, setSetting } = vi.hoisted(() => ({
  getSetting: vi.fn(),
  setSetting: vi.fn(),
}))

vi.mock('@/services/settings', () => ({
  getSetting,
  setSetting,
  SettingsKeys: { backup: 'ui.backup' },
}))

import {
  loadBackupPreferences,
  normalizeBackupPreferences,
  saveBackupPreferences,
} from '@/features/settings/services/backupPreferences'

describe('backupPreferences', () => {
  beforeEach(() => {
    getSetting.mockReset()
    setSetting.mockReset()
  })

  it('缺少设置时使用目录兜底并关闭自动备份', () => {
    const preferences = normalizeBackupPreferences({}, 'C:/backups')

    expect(preferences.directory).toBe('C:/backups')
    expect(preferences.enabled).toBe(false)
    expect(preferences.intervalMinutes).toBe(10)
    expect(preferences.retention).toBe(10)
    expect(preferences.chapterSnapshotsEnabled).toBe(true)
    expect(preferences.chapterSnapshotRetention).toBe(20)
  })

  it('会限制频率和保留份数范围', () => {
    const preferences = normalizeBackupPreferences(
      { intervalMinutes: 1, retention: 999 },
      'C:/backups',
    )

    expect(preferences.intervalMinutes).toBe(5)
    expect(preferences.retention).toBe(100)
  })

  it('读取缓存中的设置并容忍损坏 JSON', () => {
    getSetting.mockReturnValueOnce(
      JSON.stringify({ enabled: true, directory: 'D:/backups', intervalMinutes: 30, retention: 5 }),
    )

    const preferences = loadBackupPreferences('C:/fallback')
    expect(preferences.enabled).toBe(true)
    expect(preferences.directory).toBe('D:/backups')
    expect(preferences.intervalMinutes).toBe(30)

    getSetting.mockReturnValueOnce('{broken')
    expect(loadBackupPreferences('C:/fallback').directory).toBe('C:/fallback')
  })

  it('保存时写入 ui.backup', () => {
    saveBackupPreferences({
      enabled: true,
      directory: 'D:/backups',
      intervalMinutes: 10,
      retention: 10,
      lastBackupAt: null,
      chapterSnapshotsEnabled: true,
      chapterSnapshotIntervalMinutes: 10,
      chapterSnapshotRetention: 20,
    })

    expect(setSetting).toHaveBeenCalledWith(
      'ui.backup',
      JSON.stringify({
        enabled: true,
        directory: 'D:/backups',
        intervalMinutes: 10,
        retention: 10,
        lastBackupAt: null,
        chapterSnapshotsEnabled: true,
        chapterSnapshotIntervalMinutes: 10,
        chapterSnapshotRetention: 20,
      }),
    )
  })
})
