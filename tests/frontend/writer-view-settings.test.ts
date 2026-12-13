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
      ...DEFAULT_WRITER_VIEW_SETTINGS,
      showSystemTime: true,
      showWordSpeed: true,
    })
  })

  it('keeps an independent palette and clamps invalid custom colors', () => {
    expect(
      normalizeWriterViewSettings({
        appearanceMode: 'independent',
        paletteId: 'night',
        customPaperEnabled: true,
        customPaperColor: '#123456',
        customPaperOpacity: 0.62,
        customTextEnabled: true,
        customTextColor: '#abcdef',
      }),
    ).toEqual({
      ...DEFAULT_WRITER_VIEW_SETTINGS,
      appearanceMode: 'independent',
      paletteId: 'night',
      customPaperEnabled: true,
      customPaperColor: '#123456',
      customPaperOpacity: 0.6,
      customTextEnabled: true,
      customTextColor: '#abcdef',
    })

    expect(
      normalizeWriterViewSettings({
        appearanceMode: 'unknown',
        paletteId: 'missing',
        customPaperColor: 'not-a-color',
        customPaperOpacity: 9,
        customTextColor: 42,
      }),
    ).toEqual({
      ...DEFAULT_WRITER_VIEW_SETTINGS,
      customPaperOpacity: 1,
    })
  })

  it('normalizes chrome and sidebar color overrides', () => {
    expect(
      normalizeWriterViewSettings({ chromeColor: '#123456', sidebarColor: '#ABCDEF' }),
    ).toMatchObject({ chromeColor: '#123456', sidebarColor: '#abcdef' })
    expect(
      normalizeWriterViewSettings({ chromeColor: 'bad', sidebarColor: 42 }),
    ).toMatchObject({ chromeColor: null, sidebarColor: null })
    expect(normalizeWriterViewSettings({}).chromeColor).toBeNull()
    expect(normalizeWriterViewSettings({}).sidebarColor).toBeNull()
  })

  it('clamps chrome and sidebar opacity', () => {
    expect(
      normalizeWriterViewSettings({ chromeOpacity: 0.72, sidebarOpacity: 0.42 }),
    ).toMatchObject({ chromeOpacity: 0.7, sidebarOpacity: 0.4 })
    expect(normalizeWriterViewSettings({ chromeOpacity: -1 }).chromeOpacity).toBe(0)
    expect(normalizeWriterViewSettings({ sidebarOpacity: -1 }).sidebarOpacity).toBe(0)
    expect(normalizeWriterViewSettings({ sidebarOpacity: 9 }).sidebarOpacity).toBe(1)
    expect(normalizeWriterViewSettings({}).chromeOpacity).toBe(1)
    expect(normalizeWriterViewSettings({}).sidebarOpacity).toBe(1)
  })

  it('clamps the paper opacity range', () => {
    expect(normalizeWriterViewSettings({ customPaperOpacity: 0 }).customPaperOpacity).toBe(0.2)
    expect(normalizeWriterViewSettings({ customPaperOpacity: 2 }).customPaperOpacity).toBe(1)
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

    expect(setSetting).toHaveBeenCalledWith('ui.writer.view', JSON.stringify(view.settings.value))
  })
})
