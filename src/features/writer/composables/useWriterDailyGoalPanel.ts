import { computed, onBeforeUnmount, onMounted, ref } from 'vue'

import { getWritingStats } from '@/features/stats/services/stats'
import { useWriterDailyGoal } from '@/features/writer/composables/useWriterDailyGoal'
import type { useWriterSessionStats } from '@/features/writer/composables/useWriterSessionStats'
import type { WritingStats } from '@/types/app'

const REFRESH_INTERVAL_MS = 60_000
const SNAPSHOT_INTERVAL_MS = 1_000

type WriterSessionStats = ReturnType<typeof useWriterSessionStats>

/**
 * 每日码字计划面板的状态与刷新节奏。
 *
 * 今日已写以服务端 `writing_sessions` 汇总为准，页面可见时每分钟刷新；
 * 本次码字、专注与空闲时间来自当前写作会话，卡片打开时每秒刷新。
 */
export function useWriterDailyGoalPanel(sessionStats: WriterSessionStats) {
  const { goal, setGoal } = useWriterDailyGoal()
  const writingStats = ref<WritingStats | null>(null)
  const loading = ref(true)
  const cardOpen = ref(false)
  const dialogOpen = ref(false)
  const sessionSnapshot = ref({ words: 0, focusSeconds: 0, idleSeconds: 0 })

  let refreshTimer: number | null = null
  let snapshotTimer: number | null = null

  const todayWords = computed(() => writingStats.value?.todayCharacters ?? 0)
  const streakDays = computed(() => writingStats.value?.streakDays ?? 0)

  async function refresh(): Promise<void> {
    try {
      writingStats.value = await getWritingStats()
    } catch {
      // 统计失败不阻断写作，保留上一次结果。
    } finally {
      loading.value = false
    }
  }

  function onVisibilityChange(): void {
    if (document.visibilityState !== 'visible') return

    void refresh()
    if (cardOpen.value) syncSnapshot()
  }

  function syncSnapshot(): void {
    sessionSnapshot.value = sessionStats.snapshot()
  }

  function openCard(): void {
    cardOpen.value = true
    syncSnapshot()
    void refresh()

    if (snapshotTimer === null) {
      snapshotTimer = window.setInterval(syncSnapshot, SNAPSHOT_INTERVAL_MS)
    }
  }

  function closeCard(): void {
    cardOpen.value = false

    if (snapshotTimer !== null) {
      window.clearInterval(snapshotTimer)
      snapshotTimer = null
    }
  }

  function saveGoal(value: number): void {
    setGoal(value)
    dialogOpen.value = false
  }

  onMounted(() => {
    void refresh()
    refreshTimer = window.setInterval(() => {
      if (document.visibilityState === 'visible') void refresh()
    }, REFRESH_INTERVAL_MS)
    document.addEventListener('visibilitychange', onVisibilityChange)
  })

  onBeforeUnmount(() => {
    document.removeEventListener('visibilitychange', onVisibilityChange)

    if (refreshTimer !== null) {
      window.clearInterval(refreshTimer)
      refreshTimer = null
    }

    closeCard()
  })

  return {
    goal,
    todayWords,
    streakDays,
    loading,
    cardOpen,
    dialogOpen,
    sessionSnapshot,
    openCard,
    closeCard,
    saveGoal,
  }
}
