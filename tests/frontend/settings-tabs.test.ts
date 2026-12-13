import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'

const { getAppInfo, getStorageInfo, listTasks, loadBackupPreferences, appearance } = vi.hoisted(
  () => ({
    getAppInfo: vi.fn(),
    getStorageInfo: vi.fn(),
    listTasks: vi.fn(),
    loadBackupPreferences: vi.fn(),
    appearance: {
      setTheme: vi.fn(),
      setSkin: vi.fn(),
      setBackgroundStrength: vi.fn(),
      chooseCustomBackground: vi.fn(),
      clearCustomBackground: vi.fn(),
      resetAppearance: vi.fn(),
    },
  }),
)

const { openStorageLocation } = vi.hoisted(() => ({ openStorageLocation: vi.fn() }))
const { migrateLibrary } = vi.hoisted(() => ({ migrateLibrary: vi.fn() }))
const { migrateSystem } = vi.hoisted(() => ({ migrateSystem: vi.fn() }))

vi.mock('vue-router', () => ({
  RouterLink: { props: ['to'], template: '<a><slot /></a>' },
}))

vi.mock('@/features/settings/services/system', () => ({
  getAppInfo,
  getStorageInfo,
  openStorageLocation,
  migrateLibrary,
  migrateSystem,
}))
vi.mock('@/features/settings/services/backup', () => ({
  createBackup: vi.fn(),
  inspectBackup: vi.fn(),
  prepareRestore: vi.fn(),
  restartApp: vi.fn(),
}))
vi.mock('@/features/settings/services/backupPreferences', () => ({
  loadBackupPreferences,
  saveBackupPreferences: vi.fn(),
}))
vi.mock('@/features/tasks/services/tasks', () => ({ listTasks }))
vi.mock('@/platform/dialog', () => ({ open: vi.fn(), save: vi.fn() }))

vi.mock('@/theme/useAppearance', async () => {
  const { ref } = await import('vue')

  return {
    BACKGROUND_STRENGTH_RANGE: { min: 10, max: 90, step: 5 },
    useAppearance: () => ({
      theme: ref('light'),
      skinId: ref('default'),
      backgroundStrength: ref(50),
      skins: ref([
        { id: 'default', name: '宣纸', description: '默认暖白纸面，最克制。' },
        { id: 'custom', name: '自定义', description: '选择一张本地图片作为背景。' },
      ]),
      customBackgroundPath: ref(null),
      customBackgroundUrl: ref(null),
      setTheme: appearance.setTheme,
      setSkin: appearance.setSkin,
      setBackgroundStrength: appearance.setBackgroundStrength,
      chooseCustomBackground: appearance.chooseCustomBackground,
      clearCustomBackground: appearance.clearCustomBackground,
      resetAppearance: appearance.resetAppearance,
    }),
  }
})

import SettingsPage from '@/features/settings/pages/SettingsPage.vue'

describe('SettingsPage 分类标签', () => {
  beforeEach(() => {
    getAppInfo.mockResolvedValue({ name: 'Ripple', version: '0.1.0' })
    openStorageLocation.mockReset()
    migrateLibrary.mockReset()
    migrateSystem.mockReset()
    getStorageInfo.mockResolvedValue({
      dataRoot: 'C:/Ripple',
      systemRoot: 'C:/Ripple',
      databasePath: 'C:/Ripple/database/app.sqlite',
      databaseSizeBytes: 1024,
      libraryRoot: 'C:/Ripple/library',
      booksDir: 'C:/Ripple/library/books',
      booksSizeBytes: 512,
      attachmentsDir: 'C:/Ripple/library/attachments',
      attachmentsSizeBytes: 128,
      coversDir: 'C:/Ripple/library/covers',
      coversSizeBytes: 64,
      backgroundsDir: 'C:/Ripple/library/backgrounds',
      backgroundsSizeBytes: 32,
      fontsDir: 'C:/Ripple/library/fonts',
      fontsSizeBytes: 16,
      soundsDir: 'C:/Ripple/library/sounds',
      soundsSizeBytes: 8,
      exportsDir: 'C:/Ripple/library/exports',
      exportsSizeBytes: 0,
      cacheDir: 'C:/Ripple/cache',
      cacheSizeBytes: 256,
      backupsDir: 'C:/Ripple/backups',
      backupsSizeBytes: 2048,
      logsDir: 'C:/Ripple/logs',
      logsSizeBytes: 128,
      importSessionsDir: 'C:/Ripple/database/import-sessions',
      importSessionsSizeBytes: 0,
      bookCount: 2,
      libraryDiskFreeBytes: 1024 * 1024,
      systemDiskFreeBytes: 2 * 1024 * 1024,
    })
    listTasks.mockResolvedValue([])
    loadBackupPreferences.mockReturnValue({
      enabled: false,
      directory: 'C:/Ripple/backups',
      intervalMinutes: 10,
      retention: 10,
      lastBackupAt: null,
      chapterSnapshotsEnabled: true,
      chapterSnapshotIntervalMinutes: 10,
      chapterSnapshotRetention: 20,
    })
  })

  it('默认显示外观，并可按 tab 切换分类内容', async () => {
    const wrapper = mount(SettingsPage)
    await flushPromises()

    const hidden = (id: string) =>
      (wrapper.get(`#${id}`).attributes('style') ?? '').includes('display: none')

    expect(wrapper.get('#settings-tab-appearance').attributes('aria-selected')).toBe('true')
    expect(hidden('settings-panel-appearance')).toBe(false)
    expect(wrapper.text()).toContain('跟随与独立')
    expect(hidden('settings-panel-backup')).toBe(true)

    await wrapper.get('#settings-tab-backup').trigger('click')
    expect(wrapper.get('#settings-tab-backup').attributes('aria-selected')).toBe('true')
    expect(hidden('settings-panel-backup')).toBe(false)
    expect(hidden('settings-panel-appearance')).toBe(true)
    expect(wrapper.text()).toContain('不含导入字体')

    await wrapper.get('#settings-tab-data').trigger('click')
    expect(hidden('settings-panel-data')).toBe(false)
    expect(wrapper.text()).toContain('C:/Ripple/library/backgrounds')
    expect(wrapper.text()).toContain('C:/Ripple/logs')

    const openDatabase = wrapper
      .findAll('button')
      .find((button) => button.text().trim() === '打开位置')
    await openDatabase!.trigger('click')
    expect(openStorageLocation).toHaveBeenCalledWith('database')

    await wrapper.get('#settings-tab-about').trigger('click')
    expect(hidden('settings-panel-about')).toBe(false)
    expect(wrapper.text()).toContain('0.1.0')
  })
})
