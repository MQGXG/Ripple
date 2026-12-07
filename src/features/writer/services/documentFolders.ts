import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import {
  DocumentFolderDeleteResultSchema,
  DocumentFolderListSchema,
  DocumentFolderSchema,
} from '@/services/ipc/schemas'
import type { DocumentFolder, DocumentFolderDeleteResult } from '@/types/app'

export interface CreateDocumentFolderDraft {
  workId: string
  name: string
  parentId?: string | null
}

export async function listDocumentFolders(workId: string): Promise<DocumentFolder[]> {
  const raw = await invokeCommand<unknown>(Commands.documentFoldersList, {
    input: { workId },
  })
  return DocumentFolderListSchema.parse(raw)
}

export async function createDocumentFolder(
  draft: CreateDocumentFolderDraft,
): Promise<DocumentFolder> {
  const raw = await invokeCommand<unknown>(Commands.documentFoldersCreate, {
    input: {
      workId: draft.workId,
      name: draft.name,
      parentId: draft.parentId ?? null,
    },
  })

  return DocumentFolderSchema.parse(raw)
}

export async function renameDocumentFolder(id: string, name: string): Promise<DocumentFolder> {
  const raw = await invokeCommand<unknown>(Commands.documentFoldersRename, {
    input: { id, name },
  })

  return DocumentFolderSchema.parse(raw)
}

export async function deleteDocumentFolder(
  id: string,
): Promise<DocumentFolderDeleteResult> {
  const raw = await invokeCommand<unknown>(Commands.documentFoldersDelete, { id })
  return DocumentFolderDeleteResultSchema.parse(raw)
}
