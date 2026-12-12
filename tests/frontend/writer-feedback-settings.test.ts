import { beforeEach, describe, expect, it, vi } from 'vitest'

const { getSetting, setSetting } = vi.hoisted(() => ({
  getSetting: vi.fn<() => string | null>(() => null),
  setSetting: vi.fn(),
}))

vi.mock('@/services/settings', () => ({
  getSetting,
  setSetting,
  SettingsKeys: { writerFeedback: 'ui.writer.feedback' },
}))

import {
  DEFAULT_WRITER_FEEDBACK_SETTINGS,
  normalizeWriterFeedbackSettings,
  useWriterFeedbackSettings,
} from '@/features/writer/composables/useWriterFeedbackSettings'
import {
  customSoundIdOf,
  customSoundPresetId,
} from '@/features/writer/services/feedback/presets'

describe('normalizeWriterFeedbackSettings', () => {
  it('returns defaults for invalid input', () => {
    expect(normalizeWriterFeedbackSettings(null)).toEqual(
      DEFAULT_WRITER_FEEDBACK_SETTINGS,
    )
    expect(normalizeWriterFeedbackSettings('bad')).toEqual(
      DEFAULT_WRITER_FEEDBACK_SETTINGS,
    )
  })

  it('keeps valid values and clamps volume and playback rate', () => {
    expect(
      normalizeWriterFeedbackSettings({
        soundEnabled: true,
        soundPreset: 'spring',
        volume: 4,
        playbackRate: 0.1,
        effectPreset: 'galaxy',
      }),
    ).toEqual({
      soundEnabled: true,
      soundPreset: 'spring',
      volume: 1,
      playbackRate: 0.5,
      effectPreset: 'galaxy',
    })
  })

  it('rejects unknown presets but keeps imported sound ids', () => {
    expect(
      normalizeWriterFeedbackSettings({
        soundPreset: 'unknown',
        effectPreset: 'unknown',
      }),
    ).toMatchObject({
      soundPreset: DEFAULT_WRITER_FEEDBACK_SETTINGS.soundPreset,
      effectPreset: DEFAULT_WRITER_FEEDBACK_SETTINGS.effectPreset,
    })

    expect(
      normalizeWriterFeedbackSettings({ soundPreset: 'custom:sound-1' }).soundPreset,
    ).toBe('custom:sound-1')
  })
})

describe('useWriterFeedbackSettings', () => {
  beforeEach(() => {
    getSetting.mockReset()
    getSetting.mockReturnValue(null)
    setSetting.mockReset()
  })

  it('loads defaults and persists updates', () => {
    const feedback = useWriterFeedbackSettings()

    expect(feedback.settings.value).toEqual(DEFAULT_WRITER_FEEDBACK_SETTINGS)

    feedback.update({
      ...DEFAULT_WRITER_FEEDBACK_SETTINGS,
      soundEnabled: true,
      effectPreset: 'confetti',
    })

    expect(setSetting).toHaveBeenCalledWith(
      'ui.writer.feedback',
      JSON.stringify(feedback.settings.value),
    )
  })

  it('resets to defaults', () => {
    const feedback = useWriterFeedbackSettings()
    feedback.patch({ soundEnabled: true, volume: 0.2 })

    feedback.reset()

    expect(feedback.settings.value).toEqual(DEFAULT_WRITER_FEEDBACK_SETTINGS)
  })
})

describe('custom sound preset ids', () => {
  it('round-trips custom sound ids', () => {
    expect(customSoundPresetId('sound-1')).toBe('custom:sound-1')
    expect(customSoundIdOf('custom:sound-1')).toBe('sound-1')
    expect(customSoundIdOf('piano')).toBeNull()
  })
})
