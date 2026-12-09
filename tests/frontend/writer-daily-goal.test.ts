import { beforeEach, describe, expect, it, vi } from 'vitest'

const { getSetting, setSetting } = vi.hoisted(() => ({
  getSetting: vi.fn(),
  setSetting: vi.fn(),
}))

vi.mock('@/services/settings', () => ({
  getSetting,
  setSetting,
  SettingsKeys: {
    writerDailyGoal: 'ui.writer.dailyGoal',
  },
}))

import {
  DEFAULT_WRITER_DAILY_GOAL,
  MAX_WRITER_DAILY_GOAL,
  MIN_WRITER_DAILY_GOAL,
  normalizeWriterDailyGoal,
  useWriterDailyGoal,
} from '@/features/writer/composables/useWriterDailyGoal'

describe('useWriterDailyGoal', () => {
  beforeEach(() => {
    getSetting.mockReset()
    setSetting.mockReset()
  })

  it('falls back to the default when the stored value is missing or broken', () => {
    expect(normalizeWriterDailyGoal(undefined)).toBe(DEFAULT_WRITER_DAILY_GOAL)
    expect(normalizeWriterDailyGoal('not-a-number')).toBe(DEFAULT_WRITER_DAILY_GOAL)
    expect(normalizeWriterDailyGoal(Number.NaN)).toBe(DEFAULT_WRITER_DAILY_GOAL)
  })

  it('clamps and rounds out-of-range targets', () => {
    expect(normalizeWriterDailyGoal(50)).toBe(MIN_WRITER_DAILY_GOAL)
    expect(normalizeWriterDailyGoal(999_999)).toBe(MAX_WRITER_DAILY_GOAL)
    expect(normalizeWriterDailyGoal(2500.6)).toBe(2501)
  })

  it('loads the persisted target', () => {
    getSetting.mockReturnValue('6000')

    const { goal } = useWriterDailyGoal()

    expect(goal.value).toBe(6000)
  })

  it('normalizes and persists updates', () => {
    getSetting.mockReturnValue(null)

    const { goal, setGoal } = useWriterDailyGoal()
    expect(goal.value).toBe(DEFAULT_WRITER_DAILY_GOAL)

    setGoal(50)

    expect(goal.value).toBe(MIN_WRITER_DAILY_GOAL)
    expect(setSetting).toHaveBeenCalledWith('ui.writer.dailyGoal', '100')
  })
})
