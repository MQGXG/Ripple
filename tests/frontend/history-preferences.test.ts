import { describe, expect, it } from 'vitest'

import {
  DEFAULT_HISTORY_PREFERENCES,
  normalizeHistoryPreferences,
} from '@/features/writer/services/historyPreferences'

describe('normalizeHistoryPreferences', () => {
  it('缺失字段使用默认值', () => {
    expect(normalizeHistoryPreferences({})).toEqual(DEFAULT_HISTORY_PREFERENCES)
    expect(normalizeHistoryPreferences(null)).toEqual(DEFAULT_HISTORY_PREFERENCES)
  })

  it('保留合法值', () => {
    const result = normalizeHistoryPreferences({
      autoSnapshotMinutes: 5,
      autoRetention: 100,
      manualRetention: 50,
      maxBytes: 100 * 1024 * 1024,
    })

    expect(result).toEqual({
      autoSnapshotMinutes: 5,
      autoRetention: 100,
      manualRetention: 50,
      maxBytes: 100 * 1024 * 1024,
    })
  })

  it('收敛越界与非法值', () => {
    const result = normalizeHistoryPreferences({
      autoSnapshotMinutes: 0,
      autoRetention: -1,
      manualRetention: 999999,
      maxBytes: 'invalid',
    })

    expect(result.autoSnapshotMinutes).toBe(1)
    expect(result.autoRetention).toBe(1)
    expect(result.manualRetention).toBe(5000)
    expect(result.maxBytes).toBe(DEFAULT_HISTORY_PREFERENCES.maxBytes)
  })
})
