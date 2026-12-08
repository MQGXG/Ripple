import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { DocumentSnapshotResultSchema } from '@/services/ipc/schemas'
import type { DocumentSnapshotResult } from '@/types/app'

export interface DocumentSnapshotOptions {
  force?: boolean
  minIntervalSeconds?: number
  retention?: number
}

export async function snapshotDocument(
  id: string,
  options: DocumentSnapshotOptions = {},
): Promise<DocumentSnapshotResult> {
  const raw = await invokeCommand<unknown>(Commands.documentsSnapshot, {
    input: {
      id,
      force: options.force ?? false,
      minIntervalSeconds: options.minIntervalSeconds ?? 600,
      retention: options.retention ?? 20,
    },
  })
  return DocumentSnapshotResultSchema.parse(raw)
}
