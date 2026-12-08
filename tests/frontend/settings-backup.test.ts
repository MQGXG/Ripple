import { beforeEach, describe, expect, it, vi } from 'vitest'

const { invokeCommand } = vi.hoisted(() => ({ invokeCommand: vi.fn() }))

vi.mock('@/services/ipc/invoke', () => ({ invokeCommand }))

import { Commands } from '@/services/ipc/commands'
import {
  createAutoBackup,
  createBackup,
  inspectBackup,
  prepareRestore,
  restartApp,
} from '@/features/settings/services/backup'

describe('备份与恢复 service', () => {
  beforeEach(() => {
    invokeCommand.mockReset()
  })

  it('创建备份并解析结果', async () => {
    invokeCommand.mockResolvedValue({
      path: 'C:/backup.zip',
      bytes: 1024,
      files: 3,
      createdAt: '2026-12-08T00:00:00Z',
    })

    const result = await createBackup('C:/backup.zip')

    expect(invokeCommand).toHaveBeenCalledWith(Commands.backupCreate, {
      input: { path: 'C:/backup.zip' },
    })
    expect(result.files).toBe(3)
  })

  it('检查备份并返回清单摘要', async () => {
    invokeCommand.mockResolvedValue({
      appVersion: '0.0.0',
      schemaVersion: '1',
      createdAt: '2026-12-08T00:00:00Z',
      files: 4,
      bytes: 2048,
      formatVersion: 1,
    })

    const result = await inspectBackup('C:/backup.zip')

    expect(result.formatVersion).toBe(1)
    expect(result.files).toBe(4)
  })

  it('准备恢复并返回重启标记', async () => {
    invokeCommand.mockResolvedValue({
      requiresRestart: true,
      files: 4,
      bytes: 2048,
      createdAt: '2026-12-08T00:00:00Z',
    })

    const result = await prepareRestore('C:/backup.zip')

    expect(result.requiresRestart).toBe(true)
  })

  it('调用 app_restart', async () => {
    invokeCommand.mockResolvedValue(undefined)

    await restartApp()

    expect(invokeCommand).toHaveBeenCalledWith(Commands.appRestart)
  })

  it('自动备份调用 backup_create_auto', async () => {
    invokeCommand.mockResolvedValue({
      path: 'C:/backups/ripple-auto-1.zip',
      bytes: 1024,
      files: 3,
      createdAt: '2026-12-08T00:00:00Z',
    })

    const result = await createAutoBackup('C:/backups', 10)

    expect(invokeCommand).toHaveBeenCalledWith(Commands.backupCreateAuto, {
      input: { directory: 'C:/backups', retention: 10 },
    })
    expect(result.files).toBe(3)
  })
})
