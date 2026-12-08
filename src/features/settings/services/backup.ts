import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import {
  BackupInspectionSchema,
  BackupSummarySchema,
  RestorePreparationSchema,
} from '@/services/ipc/schemas'
import type {
  BackupInspection,
  BackupSummary,
  RestorePreparation,
} from '@/types/app'

export async function createBackup(path: string): Promise<BackupSummary> {
  const raw = await invokeCommand<unknown>(Commands.backupCreate, {
    input: { path },
  })
  return BackupSummarySchema.parse(raw)
}

export async function createAutoBackup(
  directory: string,
  retention: number,
): Promise<BackupSummary> {
  const raw = await invokeCommand<unknown>(Commands.backupCreateAuto, {
    input: { directory, retention },
  })
  return BackupSummarySchema.parse(raw)
}

export async function inspectBackup(path: string): Promise<BackupInspection> {
  const raw = await invokeCommand<unknown>(Commands.backupInspect, {
    input: { path },
  })
  return BackupInspectionSchema.parse(raw)
}

export async function prepareRestore(path: string): Promise<RestorePreparation> {
  const raw = await invokeCommand<unknown>(Commands.backupPrepareRestore, {
    input: { path },
  })
  return RestorePreparationSchema.parse(raw)
}

export async function restartApp(): Promise<void> {
  await invokeCommand<void>(Commands.appRestart)
}
