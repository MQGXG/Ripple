import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import {
  DocumentHistoryCleanupResultSchema,
  DocumentHistoryStatsSchema,
} from '@/services/ipc/schemas'
import type { DocumentHistoryCleanupResult, DocumentHistoryStats } from '@/types/app'

export type HistoryCleanupScope = 'document' | 'olderThan' | 'all'

export interface CleanupHistoryDraft {
  scope: HistoryCleanupScope
  documentId?: string
  olderThanDays?: number
}

export async function getDocumentHistoryStats(
  documentId?: string | null,
): Promise<DocumentHistoryStats> {
  const raw = await invokeCommand<unknown>(Commands.documentsHistoryStats, {
    input: { documentId: documentId ?? null },
  })

  return DocumentHistoryStatsSchema.parse(raw)
}

export async function cleanupDocumentHistory(
  draft: CleanupHistoryDraft,
): Promise<DocumentHistoryCleanupResult> {
  const raw = await invokeCommand<unknown>(Commands.documentsHistoryCleanup, {
    input: {
      scope: draft.scope,
      documentId: draft.documentId,
      olderThanDays: draft.olderThanDays,
    },
  })

  return DocumentHistoryCleanupResultSchema.parse(raw)
}
