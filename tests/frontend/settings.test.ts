import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const TAURI_KEY = '__TAURI_INTERNALS__'

interface SettingsModule {
  initializeSettings: () => Promise<void>
  getSetting: (key: string) => string | null
  setSetting: (key: string, valueJson: string) => void
  isSettingsPersistEnabled: () => boolean
}

async function loadSettingsModule(
  invoke: (command: string, args?: Record<string, unknown>) => Promise<unknown>,
): Promise<SettingsModule> {
  vi.resetModules()
  vi.doMock('@/services/ipc/invoke', () => ({ invokeCommand: invoke }))

  return import('@/services/settings')
}

function enableTauriRuntime(): void {
  ;(window as unknown as Record<string, unknown>)[TAURI_KEY] = {}
}

describe('settings migration', () => {
  beforeEach(() => {
    localStorage.clear()
    delete (window as unknown as Record<string, unknown>)[TAURI_KEY]
  })

  afterEach(() => {
    vi.doUnmock('@/services/ipc/invoke')
    vi.resetModules()
  })

  it('copies legacy value into database then removes legacy key', async () => {
    enableTauriRuntime()
    localStorage.setItem('ripple.appearance', '{"theme":"dark"}')

    const invoke = vi.fn(async (command: string) => {
      if (command === 'settings_get_all') return { values: {} }
      return null
    })
    const settings = await loadSettingsModule(invoke)

    await settings.initializeSettings()

    expect(settings.getSetting('ui.appearance')).toBe('{"theme":"dark"}')
    expect(localStorage.getItem('ripple.appearance')).toBeNull()
    expect(invoke).toHaveBeenCalledWith('settings_set', {
      key: 'ui.appearance',
      valueJson: '{"theme":"dark"}',
    })
  })

  it('keeps legacy key when database write fails', async () => {
    enableTauriRuntime()
    localStorage.setItem('ripple.reader.preferences', '{"fontSize":18}')

    const invoke = vi.fn(async (command: string) => {
      if (command === 'settings_get_all') return { values: {} }
      throw new Error('write failed')
    })
    const settings = await loadSettingsModule(invoke)

    await settings.initializeSettings()

    expect(settings.getSetting('ui.reader.preferences')).toBeNull()
    expect(localStorage.getItem('ripple.reader.preferences')).toBe('{"fontSize":18}')
  })

  it('drops legacy key when database already has a value', async () => {
    enableTauriRuntime()
    localStorage.setItem('ripple.reader.chapterRules', '[]')

    const invoke = vi.fn(async (command: string) => {
      if (command === 'settings_get_all') {
        return { values: { 'ui.reader.chapterRules': '[{"id":"db"}]' } }
      }
      return null
    })
    const settings = await loadSettingsModule(invoke)

    await settings.initializeSettings()

    expect(settings.getSetting('ui.reader.chapterRules')).toBe('[{"id":"db"}]')
    expect(localStorage.getItem('ripple.reader.chapterRules')).toBeNull()
    expect(invoke).not.toHaveBeenCalledWith('settings_set', expect.anything())
  })

  it('ignores missing legacy keys', async () => {
    enableTauriRuntime()

    const invoke = vi.fn(async (command: string) => {
      if (command === 'settings_get_all') return { values: {} }
      return null
    })
    const settings = await loadSettingsModule(invoke)

    await settings.initializeSettings()

    expect(settings.getSetting('ui.appearance')).toBeNull()
    expect(invoke).not.toHaveBeenCalledWith('settings_set', expect.anything())
  })

  it('keeps corrupted legacy values untouched', async () => {
    enableTauriRuntime()
    localStorage.setItem('ripple.appearance', 'not-json')

    const invoke = vi.fn(async (command: string) => {
      if (command === 'settings_get_all') return { values: {} }
      return null
    })
    const settings = await loadSettingsModule(invoke)

    await settings.initializeSettings()

    expect(settings.getSetting('ui.appearance')).toBeNull()
    expect(localStorage.getItem('ripple.appearance')).toBe('not-json')
  })

  it('does not persist defaults when loading backend settings fails', async () => {
    enableTauriRuntime()

    const invoke = vi.fn(async () => {
      throw new Error('backend unavailable')
    })
    const settings = await loadSettingsModule(invoke)

    await settings.initializeSettings()

    expect(settings.isSettingsPersistEnabled()).toBe(false)

    invoke.mockClear()
    settings.setSetting('ui.appearance', '{"theme":"light"}')

    expect(invoke).not.toHaveBeenCalledWith('settings_set', expect.anything())
  })

  it('persists and reloads non-legacy keys in browser mode', async () => {
    const invoke = vi.fn()
    const settings = await loadSettingsModule(invoke)

    await settings.initializeSettings()
    settings.setSetting('ui.writer.typography', '{"fontSize":20}')

    expect(localStorage.getItem('ui.writer.typography')).toBe('{"fontSize":20}')

    const reloaded = await loadSettingsModule(invoke)
    await reloaded.initializeSettings()

    expect(reloaded.getSetting('ui.writer.typography')).toBe('{"fontSize":20}')
  })
})
