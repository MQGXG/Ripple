import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import {
  DocumentDetailSchema,
  DocumentSummaryListSchema,
  DocumentSummarySchema,
  DocumentTreeItemListSchema,
  DocumentWordTotalSchema,
  OutlineDocumentListSchema,
  RecentDocumentListSchema,
} from '@/services/ipc/schemas'
import type {
  DocumentDetail,
  DocumentSummary,
  DocumentTreeItem,
  OutlineCategory,
  OutlineDocument,
  RecentDocument,
} from '@/types/app'

export type DocumentListStatus = 'active' | 'deleted'

export interface DocumentListFilter {
  /** 作品 ID；写作页必须传，避免跨作品串数据。 */
  workId?: string
  /** 省略表示全部；null 表示未分组；字符串表示指定文件夹。 */
  folderId?: string | null
  status?: DocumentListStatus
  /** 回收站范围：chapter 只看章节，outline 只看大纲；省略时活动列表为章节、回收站为全部。 */
  scope?: 'chapter' | 'outline'
  query?: string
  limit?: number
}

export interface CreateDocumentDraft {
  workId?: string
  title?: string
  folderId?: string | null
  contentJson?: Record<string, unknown>
  /** 大纲分类；缺省为普通章节。角色设定由角色绑定派生，不允许直接写入。 */
  outlineKind?: Exclude<OutlineCategory, 'character'>
}

export interface UpdateDocumentDraft {
  id: string
  baseRevision: number
  contentJson: Record<string, unknown>
}

/** 首页「继续写作」：最近更新的活动章节。 */
export async function listRecentDocuments(limit = 1): Promise<RecentDocument[]> {
  const raw = await invokeCommand<unknown>(Commands.documentsRecent, { limit })
  return RecentDocumentListSchema.parse(raw)
}

export async function listDocuments(
  filter: DocumentListFilter = {},
): Promise<DocumentSummary[]> {
  const input: Record<string, unknown> = {
    workId: filter.workId,
    status: filter.status,
    scope: filter.scope,
    query: filter.query,
    limit: filter.limit,
  }

  if ('folderId' in filter) {
    input.folderId = filter.folderId
  }

  const raw = await invokeCommand<unknown>(Commands.documentsList, { input })
  return DocumentSummaryListSchema.parse(raw)
}

/** 作品目录轻量列表；用于长作品侧栏与整本导出，不返回正文预览。 */
export async function listDocumentTree(
  workId: string,
  query?: string,
): Promise<DocumentTreeItem[]> {
  const raw = await invokeCommand<unknown>(Commands.documentsTree, {
    input: { workId, query },
  })
  return DocumentTreeItemListSchema.parse(raw)
}

/** 当前作品未删除文档的字数合计，用于状态栏的“全书字数”。 */
export async function getDocumentWordTotal(workId: string): Promise<number> {
  const raw = await invokeCommand<unknown>(Commands.documentsWordTotal, {
    input: { workId },
  })
  return DocumentWordTotalSchema.parse(raw)
}

/** 大纲列表：显式分类文档 + 角色设定绑定文档。 */
export async function listOutlineDocuments(workId: string): Promise<OutlineDocument[]> {
  const raw = await invokeCommand<unknown>(Commands.documentsOutlineList, {
    input: { workId },
  })
  return OutlineDocumentListSchema.parse(raw)
}

export async function createDocument(draft: CreateDocumentDraft = {}): Promise<DocumentDetail> {
  const raw = await invokeCommand<unknown>(Commands.documentsCreate, {
    input: {
      workId: draft.workId,
      title: draft.title,
      folderId: draft.folderId ?? null,
      contentJson: draft.contentJson,
      outlineKind: draft.outlineKind,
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

/** 重排当前作品内的章节；orderedIds 只包含需要调整的章节。 */
export async function reorderDocuments(
  workId: string,
  orderedIds: string[],
): Promise<void> {
  await invokeCommand<void>(Commands.documentsReorder, {
    input: { workId, orderedIds },
  })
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
