import { beforeEach, describe, expect, it, vi } from 'vitest'

const { invokeCommand } = vi.hoisted(() => ({ invokeCommand: vi.fn() }))

vi.mock('@/services/ipc/invoke', () => ({ invokeCommand }))

import { migrateLibrary, migrateSystem } from '@/features/settings/services/system'

describe('资料库位置迁移 service', () => {
  beforeEach(() => {
    invokeCommand.mockReset()
  })

  it('调用迁移命令并解析结果', async () => {
    invokeCommand.mockResolvedValue({
      targetPath: 'D:/RippleLibrary',
      files: 3,
      bytes: 1024,
      requiresRestart: true,
      sourceRemovalScheduled: true,
    })

    const result = await migrateLibrary('D:/RippleLibrary', true)

    expect(invokeCommand).toHaveBeenCalledWith('storage_migrate_library', {
      targetPath: 'D:/RippleLibrary',
      removeSource: true,
    })
    expect(result).toEqual({
      targetPath: 'D:/RippleLibrary',
      files: 3,
      bytes: 1024,
      requiresRestart: true,
      sourceRemovalScheduled: true,
    })
  })

  it('调用系统数据迁移命令并解析结果', async () => {
    invokeCommand.mockResolvedValue({
      targetPath: 'D:/RippleSystem',
      databaseBytes: 2048,
      backupFiles: 2,
      backupBytes: 4096,
      requiresRestart: true,
      sourceRemovalScheduled: false,
    })

    const result = await migrateSystem('D:/RippleSystem', false)

    expect(invokeCommand).toHaveBeenCalledWith('storage_migrate_system', {
      targetPath: 'D:/RippleSystem',
      removeSource: false,
    })
    expect(result).toEqual({
      targetPath: 'D:/RippleSystem',
      databaseBytes: 2048,
      backupFiles: 2,
      backupBytes: 4096,
      requiresRestart: true,
      sourceRemovalScheduled: false,
    })
  })
})
