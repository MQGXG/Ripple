import { ref } from 'vue'

import { getSetting, setSetting, SettingsKeys } from '@/services/settings'

export const DEFAULT_WRITER_DAILY_GOAL = 4000
export const MIN_WRITER_DAILY_GOAL = 100
export const MAX_WRITER_DAILY_GOAL = 100_000

const STORAGE_KEY = SettingsKeys.writerDailyGoal

/** 目标字数只接受正整数，越界时夹取到允许范围，非法值回退默认值。 */
export function normalizeWriterDailyGoal(raw: unknown): number {
  const value = typeof raw === 'number' ? raw : Number(raw)

  if (!Number.isFinite(value)) return DEFAULT_WRITER_DAILY_GOAL

  return Math.min(MAX_WRITER_DAILY_GOAL, Math.max(MIN_WRITER_DAILY_GOAL, Math.round(value)))
}

function loadDailyGoal(): number {
  try {
    const raw = getSetting(STORAGE_KEY)
    return raw ? normalizeWriterDailyGoal(JSON.parse(raw)) : DEFAULT_WRITER_DAILY_GOAL
  } catch {
    // 旧值损坏时回退默认目标，不影响写作。
    return DEFAULT_WRITER_DAILY_GOAL
  }
}

/** 每日码字计划目标：本地设置持久化，跨作品共用。 */
export function useWriterDailyGoal() {
  const goal = ref(loadDailyGoal())

  function setGoal(next: number): void {
    goal.value = normalizeWriterDailyGoal(next)

    try {
      setSetting(STORAGE_KEY, JSON.stringify(goal.value))
    } catch {
      // 写入失败仍保留当前会话内的目标值。
    }
  }

  return { goal, setGoal }
}
