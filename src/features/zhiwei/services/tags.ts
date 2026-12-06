import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { TagUsageListSchema } from '@/services/ipc/schemas'
import type { TagUsage } from '@/types/app'

export async function listTags(): Promise<TagUsage[]> {
  const raw = await invokeCommand<unknown>(Commands.tagsList)
  return TagUsageListSchema.parse(raw)
}
