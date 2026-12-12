import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { AppInfoSchema, LibraryMigrationSchema, StorageInfoSchema, SystemMigrationSchema } from '@/services/ipc/schemas'
import type { AppInfo, LibraryMigration, StorageInfo, SystemMigration } from '@/types/app'

export type StorageLocationKind =
  | 'data-root'
  | 'system-root'
  | 'database'
  | 'library'
  | 'books'
  | 'attachments'
  | 'covers'
  | 'backgrounds'
  | 'fonts'
  | 'sounds'
  | 'exports'
  | 'cache'
  | 'backups'
  | 'logs'
  | 'import-sessions'

export async function getAppInfo(): Promise<AppInfo> {
  const raw = await invokeCommand<unknown>(Commands.systemGetAppInfo)
  return AppInfoSchema.parse(raw)
}

export async function getStorageInfo(): Promise<StorageInfo> {
  const raw = await invokeCommand<unknown>(Commands.systemGetStorageInfo)
  return StorageInfoSchema.parse(raw)
}

export async function openStorageLocation(location: StorageLocationKind): Promise<void> {
  await invokeCommand(Commands.systemOpenStorageLocation, { location })
}

export async function migrateLibrary(
  targetPath: string,
  removeSource = false,
): Promise<LibraryMigration> {
  const raw = await invokeCommand<unknown>(Commands.storageMigrateLibrary, {
    targetPath,
    removeSource,
  })
  return LibraryMigrationSchema.parse(raw)
}

export async function migrateSystem(
  targetPath: string,
  removeSource = false,
): Promise<SystemMigration> {
  const raw = await invokeCommand<unknown>(Commands.storageMigrateSystem, {
    targetPath,
    removeSource,
  })
  return SystemMigrationSchema.parse(raw)
}

