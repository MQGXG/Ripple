import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import {
  DocumentDetailSchema,
  DocumentSummaryListSchema,
  DocumentSummarySchema,
} from '@/services/ipc/schemas'
import type { DocumentDetail, DocumentSummary } from '@/types/app'

export type DocumentListStatus = 'active' | 'deleted'

export interface DocumentListFilter {
  /** 省略表示全部；null 表示未分组；字符串表示指定文件夹。 */
  folderId?: string | null
  status?: DocumentListStatus
  query?: string
  limit?: number
}

export interface CreateDocumentDraft {
  title?: string
  folderId?: string | null
  contentJson?: Record<string, unknown>
}

export interface UpdateDocumentDraft {
  id: string
  baseRevision: number
  contentJson: Record<string, unknown>
}

export async function listDocuments(
  filter: DocumentListFilter = {},
): Promise<DocumentSummary[]> {
  const input: Record<string, unknown> = {
    status: filter.status,
    query: filter.query,
    limit: filter.limit,
  }

  if ('folderId' in filter) {
    input.folderId = filter.folderId
  }

  const raw = await invokeCommand<unknown>(Commands.documentsList, { input })
  return DocumentSummaryListSchema.parse(raw)
}

export async function createDocument(draft: CreateDocumentDraft = {}): Promise<DocumentDetail> {
  const raw = await invokeCommand<unknown>(Commands.documentsCreate, {
    input: {
      title: draft.title,
      folderId: draft.folderId ?? null,
      contentJson: draft.contentJson,
    },
  })

  return DocumentDetailSchema.parse(raw)
}

export async function getDocument(id: string): Promise<DocumentDetail> {
  const raw = await invokeCommand<unknown>(Commands.documentsGet, { id })
  return DocumentDetailSchema.parse(raw)
}

export async function updateDocument(draft: UpdateDocumentDraft): Promise<DocumentDetail> {
  const raw = await invokeCommand<unknown>(Commands.documentsUpdate, {
    input: {
      id: draft.id,
      baseRevision: draft.baseRevision,
      contentJson: draft.contentJson,
    },
  })

  return DocumentDetailSchema.parse(raw)
}

export async function renameDocument(id: string, title: string): Promise<DocumentSummary> {
  const raw = await invokeCommand<unknown>(Commands.documentsRename, {
    input: { id, title },
  })

  return DocumentSummarySchema.parse(raw)
}

export async function moveDocument(
  id: string,
  folderId: string | null,
): Promise<DocumentSummary> {
  const raw = await invokeCommand<unknown>(Commands.documentsMove, {
    input: { id, folderId },
  })

  return DocumentSummarySchema.parse(raw)
}

export async function deleteDocument(id: string): Promise<void> {
  await invokeCommand<void>(Commands.documentsDelete, { id })
}

export async function restoreDocument(id: string): Promise<DocumentDetail> {
  const raw = await invokeCommand<unknown>(Commands.documentsRestore, { id })
  return DocumentDetailSchema.parse(raw)
}

export async function purgeDocument(id: string): Promise<void> {
  await invokeCommand<void>(Commands.documentsPurge, { id })
}
