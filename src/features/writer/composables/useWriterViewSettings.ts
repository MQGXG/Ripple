import { ref } from 'vue'

import { getSetting, setSetting, SettingsKeys } from '@/services/settings'

export interface WriterViewSettings {
  showSystemTime: boolean
  hideStatusBar: boolean
  showWordSpeed: boolean
  autoLocateDocument: boolean
}

export const DEFAULT_WRITER_VIEW_SETTINGS: WriterViewSettings = {
  showSystemTime: false,
  hideStatusBar: false,
  showWordSpeed: false,
  autoLocateDocument: true,
}

const STORAGE_KEY = SettingsKeys.writerView

export function normalizeWriterViewSettings(raw: unknown): WriterViewSettings {
  if (!raw || typeof raw !== 'object') return { ...DEFAULT_WRITER_VIEW_SETTINGS }

  const value = raw as Record<string, unknown>

  return {
    showSystemTime:
      typeof value.showSystemTime === 'boolean'
        ? value.showSystemTime
        : DEFAULT_WRITER_VIEW_SETTINGS.showSystemTime,
    hideStatusBar:
      typeof value.hideStatusBar === 'boolean'
        ? value.hideStatusBar
        : DEFAULT_WRITER_VIEW_SETTINGS.hideStatusBar,
    showWordSpeed:
      typeof value.showWordSpeed === 'boolean'
        ? value.showWordSpeed
        : DEFAULT_WRITER_VIEW_SETTINGS.showWordSpeed,
    autoLocateDocument:
      typeof value.autoLocateDocument === 'boolean'
        ? value.autoLocateDocument
        : DEFAULT_WRITER_VIEW_SETTINGS.autoLocateDocument,
  }
}

function loadSettings(): WriterViewSettings {
  try {
    const raw = getSetting(STORAGE_KEY)
    return raw
      ? normalizeWriterViewSettings(JSON.parse(raw))
      : { ...DEFAULT_WRITER_VIEW_SETTINGS }
  } catch {
    return { ...DEFAULT_WRITER_VIEW_SETTINGS }
  }
}

export function useWriterViewSettings() {
  const settings = ref<WriterViewSettings>(loadSettings())

  function update(next: WriterViewSettings): void {
    settings.value = normalizeWriterViewSettings(next)
    persist()
  }

  function reset(): void {
    settings.value = { ...DEFAULT_WRITER_VIEW_SETTINGS }
    persist()
  }

  function persist(): void {
    try {
      setSetting(STORAGE_KEY, JSON.stringify(settings.value))
    } catch {
      // 设置写入失败不影响当前会话的显示选项。
    }
  }

  return { settings, update, reset }
}
