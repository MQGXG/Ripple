import { watch } from 'vue'

import {
  pickResumeDocument,
  recallLastDocument,
  rememberLastDocument,
} from '@/features/writer/services/lastDocuments'
import type { DocumentSummary } from '@/types/app'

interface WriterWorkspaceSlice {
  documents: { readonly value: DocumentSummary[] }
  activeDocument: { readonly value: DocumentSummary | null }
  openDocumentInWork: (id: string, expectedWorkId?: string) => Promise<boolean>
}

/**
 * 进入写作页时恢复章节：优先路由指定章节，其次上次打开章节，最后最近更新章节；
 * 当前章节切换后写回上次章节记录。
 */
export function useWriterLastDocument(workId: string, workspace: WriterWorkspaceSlice) {
  const { documents, activeDocument, openDocumentInWork } = workspace

  async function openPreferred(requestedDocumentId: string | null): Promise<void> {
    if (!workId) return
    if (requestedDocumentId && (await openDocumentInWork(requestedDocumentId, workId))) return

    const target = pickResumeDocument(documents.value, recallLastDocument(workId))
    if (target) {
      await openDocumentInWork(target.id, workId)
    }
  }

  watch(
    () => activeDocument.value?.id ?? null,
    (id) => {
      if (id && workId) rememberLastDocument(workId, id)
    },
  )

  return { openPreferred }
}
