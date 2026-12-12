import { ref } from 'vue'

import {
  isBuiltinSoundPreset,
  isWriterEffectPreset,
  type WriterEffectPreset,
} from '@/features/writer/services/feedback/presets'
import { getSetting, setSetting, SettingsKeys } from '@/services/settings'

export interface WriterFeedbackSettings {
  soundEnabled: boolean
  /** 内置音色 id 或 `custom:<soundId>`。 */
  soundPreset: string
  volume: number
  playbackRate: number
  effectPreset: WriterEffectPreset
}

export const DEFAULT_WRITER_FEEDBACK_SETTINGS: WriterFeedbackSettings = {
  soundEnabled: false,
  soundPreset: 'piano',
  volume: 0.6,
  playbackRate: 1,
  effectPreset: 'none',
}

const STORAGE_KEY = SettingsKeys.writerFeedback
const MIN_VOLUME = 0
const MAX_VOLUME = 1
const MIN_RATE = 0.5
const MAX_RATE = 2

function clamp(value: unknown, fallback: number, min: number, max: number): number {
  if (typeof value !== 'number' || !Number.isFinite(value)) return fallback
  return Math.min(max, Math.max(min, value))
}

function normalizeSoundPreset(value: unknown): string {
  if (typeof value !== 'string') return DEFAULT_WRITER_FEEDBACK_SETTINGS.soundPreset
  if (isBuiltinSoundPreset(value)) return value
  if (value.startsWith('custom:') && value.length > 'custom:'.length) return value
  return DEFAULT_WRITER_FEEDBACK_SETTINGS.soundPreset
}

export function normalizeWriterFeedbackSettings(raw: unknown): WriterFeedbackSettings {
  if (!raw || typeof raw !== 'object') return { ...DEFAULT_WRITER_FEEDBACK_SETTINGS }

  const value = raw as Record<string, unknown>

  return {
    soundEnabled:
      typeof value.soundEnabled === 'boolean'
        ? value.soundEnabled
        : DEFAULT_WRITER_FEEDBACK_SETTINGS.soundEnabled,
    soundPreset: normalizeSoundPreset(value.soundPreset),
    volume: clamp(
      value.volume,
      DEFAULT_WRITER_FEEDBACK_SETTINGS.volume,
      MIN_VOLUME,
      MAX_VOLUME,
    ),
    playbackRate: clamp(
      value.playbackRate,
      DEFAULT_WRITER_FEEDBACK_SETTINGS.playbackRate,
      MIN_RATE,
      MAX_RATE,
    ),
    effectPreset:
      typeof value.effectPreset === 'string' && isWriterEffectPreset(value.effectPreset)
        ? value.effectPreset
        : DEFAULT_WRITER_FEEDBACK_SETTINGS.effectPreset,
  }
}

function loadSettings(): WriterFeedbackSettings {
  try {
    const raw = getSetting(STORAGE_KEY)
    return raw
      ? normalizeWriterFeedbackSettings(JSON.parse(raw))
      : { ...DEFAULT_WRITER_FEEDBACK_SETTINGS }
  } catch {
    return { ...DEFAULT_WRITER_FEEDBACK_SETTINGS }
  }
}

export function useWriterFeedbackSettings() {
  const settings = ref<WriterFeedbackSettings>(loadSettings())

  function update(next: WriterFeedbackSettings): void {
    settings.value = normalizeWriterFeedbackSettings(next)
    persist()
  }

  function patch(partial: Partial<WriterFeedbackSettings>): void {
    update({ ...settings.value, ...partial })
  }

  function reset(): void {
    settings.value = { ...DEFAULT_WRITER_FEEDBACK_SETTINGS }
    persist()
  }

  function persist(): void {
    try {
      setSetting(STORAGE_KEY, JSON.stringify(settings.value))
    } catch {
      // 设置写入失败不影响当前会话。
    }
  }

  return { settings, update, patch, reset }
}
