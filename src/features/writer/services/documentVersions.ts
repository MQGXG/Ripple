import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import {
  DocumentDetailSchema,
  DocumentVersionDetailSchema,
  DocumentVersionSummaryListSchema,
  DocumentVersionSummarySchema,
} from '@/services/ipc/schemas'
import type {
  DocumentDetail,
  DocumentVersionDetail,
  DocumentVersionSummary,
} from '@/types/app'

export interface CreateDocumentVersionDraft {
  id: string
  baseRevision: number
  changeSummary?: string
}

export interface RestoreDocumentVersionDraft {
  id: string
  versionId: string
  baseRevision: number
}

export async function listDocumentVersions(
  documentId: string,
  limit = 50,
): Promise<DocumentVersionSummary[]> {
  const raw = await invokeCommand<unknown>(Commands.documentsListVersions, {
    documentId,
    limit,
  })

  return DocumentVersionSummaryListSchema.parse(raw)
}

export async function getDocumentVersion(
  documentId: string,
  versionId: string,
): Promise<DocumentVersionDetail> {
  const raw = await invokeCommand<unknown>(Commands.documentsGetVersion, {
    input: { documentId, versionId },
  })

  return DocumentVersionDetailSchema.parse(raw)
}

export async function createDocumentVersion(
  draft: CreateDocumentVersionDraft,
): Promise<DocumentVersionSummary> {
  const raw = await invokeCommand<unknown>(Commands.documentsCreateVersion, {
    input: {
      id: draft.id,
      baseRevision: draft.baseRevision,
      changeSummary: draft.changeSummary,
    },
  })

  return DocumentVersionSummarySchema.parse(raw)
}

export async function restoreDocumentVersion(
  draft: RestoreDocumentVersionDraft,
): Promise<DocumentDetail> {
  const raw = await invokeCommand<unknown>(Commands.documentsRestoreVersion, {
    input: {
      id: draft.id,
      versionId: draft.versionId,
      baseRevision: draft.baseRevision,
    },
  })

  return DocumentDetailSchema.parse(raw)
}
