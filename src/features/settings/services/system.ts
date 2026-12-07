import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { AppInfoSchema, StorageInfoSchema } from '@/services/ipc/schemas'
import type { AppInfo, StorageInfo } from '@/types/app'

export async function getAppInfo(): Promise<AppInfo> {
  const raw = await invokeCommand<unknown>(Commands.systemGetAppInfo)
  return AppInfoSchema.parse(raw)
}

export async function getStorageInfo(): Promise<StorageInfo> {
  const raw = await invokeCommand<unknown>(Commands.systemGetStorageInfo)
  return StorageInfoSchema.parse(raw)
}
