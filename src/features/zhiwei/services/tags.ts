import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { TagUsageListSchema } from '@/services/ipc/schemas'
import type { TagUsage } from '@/types/app'

export type TagEntityType = 'excerpt' | 'note'

export async function listTags(entityType: TagEntityType = 'excerpt'): Promise<TagUsage[]> {
  const raw = await invokeCommand<unknown>(Commands.tagsList, { entityType })
  return TagUsageListSchema.parse(raw)
}
