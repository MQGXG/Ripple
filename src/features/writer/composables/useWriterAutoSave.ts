import type { Ref } from 'vue'

import { useAutoSave } from '@/features/writer/composables/useAutoSave'
import { updateDocument } from '@/features/writer/services/documents'
import type { DocumentDetail } from '@/types/app'

export type { SaveStatus } from '@/features/writer/composables/useAutoSave'

export interface UseWriterAutoSaveOptions {
  documentId: Ref<string | null>
  baseRevision: Ref<number>
  getContent: () => Record<string, unknown> | null
  onSaved: (document: DocumentDetail) => void
}

export function useWriterAutoSave(options: UseWriterAutoSaveOptions) {
  return useAutoSave<DocumentDetail>({
    id: options.documentId,
    baseRevision: options.baseRevision,
    getContent: options.getContent,
    save: updateDocument,
    conflictCode: 'DOCUMENT_REVISION_CONFLICT',
    onSaved: options.onSaved,
  })
}
