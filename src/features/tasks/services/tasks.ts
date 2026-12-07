import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { TaskSnapshotListSchema } from '@/services/ipc/schemas'
import type { TaskSnapshot } from '@/types/app'

export async function listTasks(): Promise<TaskSnapshot[]> {
  const raw = await invokeCommand<unknown>(Commands.tasksList)
  return TaskSnapshotListSchema.parse(raw)
}
