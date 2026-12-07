import { beforeEach, describe, expect, it, vi } from 'vitest'

const { getSetting, setSetting } = vi.hoisted(() => ({
  getSetting: vi.fn<() => string | null>(() => null),
  setSetting: vi.fn(),
}))

vi.mock('@/services/settings', () => ({
  getSetting,
  setSetting,
  SettingsKeys: { writerSidebarFolds: 'ui.writer.sidebarFolds' },
}))

import {
  normalizeFoldIds,
  useWriterSidebarFolds,
} from '@/features/writer/composables/useWriterSidebarFolds'

describe('normalizeFoldIds', () => {
  it('returns empty list for invalid input', () => {
    expect(normalizeFoldIds(null)).toEqual([])
    expect(normalizeFoldIds('folder-1')).toEqual([])
  })

  it('drops empty, non-string and duplicate ids', () => {
    expect(normalizeFoldIds(['a', '', 1, null, 'a', 'b'])).toEqual(['a', 'b'])
  })

  it('limits stored ids', () => {
    const ids = Array.from({ length: 600 }, (_, index) => `folder-${index}`)

    expect(normalizeFoldIds(ids)).toHaveLength(500)
  })
})

describe('useWriterSidebarFolds', () => {
  beforeEach(() => {
    getSetting.mockReset()
    getSetting.mockReturnValue(null)
    setSetting.mockReset()
  })

  it('starts expanded', () => {
    const folds = useWriterSidebarFolds()

    expect(folds.isCollapsed('folder-1')).toBe(false)
  })

  it('toggles and persists collapsed ids', () => {
    const folds = useWriterSidebarFolds()

    folds.toggle('folder-1')
    expect(folds.isCollapsed('folder-1')).toBe(true)
    expect(setSetting).toHaveBeenLastCalledWith('ui.writer.sidebarFolds', '["folder-1"]')

    folds.toggle('folder-1')
    expect(folds.isCollapsed('folder-1')).toBe(false)
    expect(setSetting).toHaveBeenLastCalledWith('ui.writer.sidebarFolds', '[]')
  })

  it('restores stored folds and can expand all', () => {
    getSetting.mockReturnValue('["folder-1","folder-2"]')
    const folds = useWriterSidebarFolds()

    expect(folds.isCollapsed('folder-2')).toBe(true)

    folds.expandAll()
    expect(folds.isCollapsed('folder-2')).toBe(false)
    expect(setSetting).toHaveBeenLastCalledWith('ui.writer.sidebarFolds', '[]')
  })
})
