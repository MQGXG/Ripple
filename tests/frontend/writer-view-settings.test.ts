import { beforeEach, describe, expect, it, vi } from 'vitest'

const { getSetting, setSetting } = vi.hoisted(() => ({
  getSetting: vi.fn<() => string | null>(() => null),
  setSetting: vi.fn(),
}))

vi.mock('@/services/settings', () => ({
  getSetting,
  setSetting,
  SettingsKeys: { writerView: 'ui.writer.view' },
}))

import {
  DEFAULT_WRITER_VIEW_SETTINGS,
  normalizeWriterViewSettings,
  useWriterViewSettings,
} from '@/features/writer/composables/useWriterViewSettings'

describe('normalizeWriterViewSettings', () => {
  it('returns defaults for invalid input', () => {
    expect(normalizeWriterViewSettings(null)).toEqual(DEFAULT_WRITER_VIEW_SETTINGS)
    expect(normalizeWriterViewSettings('bad')).toEqual(DEFAULT_WRITER_VIEW_SETTINGS)
  })

  it('keeps booleans and rejects non-boolean values', () => {
    expect(
      normalizeWriterViewSettings({
        showSystemTime: true,
        hideStatusBar: 'yes',
        showWordSpeed: true,
        autoLocateDocument: 'no',
      }),
    ).toEqual({
      showSystemTime: true,
      hideStatusBar: false,
      showWordSpeed: true,
      autoLocateDocument: DEFAULT_WRITER_VIEW_SETTINGS.autoLocateDocument,
    })
  })
})

describe('useWriterViewSettings', () => {
  beforeEach(() => {
    getSetting.mockReset()
    getSetting.mockReturnValue(null)
    setSetting.mockReset()
  })

  it('loads defaults when no setting is stored', () => {
    const view = useWriterViewSettings()

    expect(view.settings.value).toEqual(DEFAULT_WRITER_VIEW_SETTINGS)
  })

  it('persists updates', () => {
    const view = useWriterViewSettings()

    view.update({
      ...DEFAULT_WRITER_VIEW_SETTINGS,
      hideStatusBar: true,
      showSystemTime: true,
    })

    expect(setSetting).toHaveBeenCalledWith(
      'ui.writer.view',
      JSON.stringify(view.settings.value),
    )
  })
})
