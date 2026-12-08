import { onMounted, onUnmounted } from 'vue'

import { getStorageInfo } from '@/features/settings/services/system'
import { createAutoBackup } from '@/features/settings/services/backup'
import {
  loadBackupPreferences,
  saveBackupPreferences,
} from '@/features/settings/services/backupPreferences'
import { flushSettings } from '@/services/settings'

const CHECK_INTERVAL_MS = 60_000

function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

/** 在应用打开期间按设置频率触发自动备份；关闭应用后由用户下次打开补跑。 */
export function useAutoBackup() {
  let timer: number | null = null
  let startTimer: number | null = null
  let running = false
  let fallbackDirectory = ''

  async function runIfDue() {
    if (running || !fallbackDirectory) return

    const preferences = loadBackupPreferences(fallbackDirectory)
    if (!preferences.enabled || !preferences.directory) return

    const last = preferences.lastBackupAt
      ? Date.parse(preferences.lastBackupAt)
      : 0
    const interval = preferences.intervalMinutes * 60_000

    if (Number.isFinite(last) && last > 0 && Date.now() - last < interval) {
      return
    }

    running = true

    try {
      const summary = await createAutoBackup(
        preferences.directory,
        preferences.retention,
      )
      const lastBackupAt = new Date().toISOString()
      saveBackupPreferences({ ...preferences, lastBackupAt })
      await flushSettings()
      window.dispatchEvent(
        new CustomEvent('ripple:backup-updated', {
          detail: { lastBackupAt, path: summary.path, auto: true },
        }),
      )
    } catch (cause) {
      // 自动备份失败不能打断写作；设置页可手动重试。
      console.warn('自动备份失败', cause)
    } finally {
      running = false
    }
  }

  onMounted(async () => {
    if (!isTauriRuntime()) return

    try {
      const storage = await getStorageInfo()
      fallbackDirectory = storage.backupsDir
    } catch {
      return
    }

    // 避免刚启动就与数据库初始化、书籍加载抢 I/O。
    startTimer = window.setTimeout(() => {
      startTimer = null
      void runIfDue()
    }, CHECK_INTERVAL_MS)

    timer = window.setInterval(() => {
      void runIfDue()
    }, CHECK_INTERVAL_MS)
  })

  onUnmounted(() => {
    if (startTimer !== null) window.clearTimeout(startTimer)
    if (timer !== null) window.clearInterval(timer)
    startTimer = null
    timer = null
  })
}
