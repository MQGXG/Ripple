import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { DocumentAssetSchema } from '@/services/ipc/schemas'
import type { DocumentAsset } from '@/types/app'

export interface UploadDocumentAssetDraft {
  documentId: string
  sourcePath: string
}

export async function uploadDocumentAsset(
  draft: UploadDocumentAssetDraft,
): Promise<DocumentAsset> {
  const raw = await invokeCommand<unknown>(Commands.documentsUploadAsset, {
    input: {
      documentId: draft.documentId,
      sourcePath: draft.sourcePath,
    },
  })

  return DocumentAssetSchema.parse(raw)
}
