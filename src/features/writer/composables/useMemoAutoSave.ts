import type { Ref } from 'vue'

import { useAutoSave } from '@/features/writer/composables/useAutoSave'
import { updateMemo } from '@/features/writer/services/memos'
import type { MemoDetail } from '@/types/app'

export interface UseMemoAutoSaveOptions {
  memoId: Ref<string | null>
  baseRevision: Ref<number>
  getContent: () => Record<string, unknown> | null
  onSaved: (memo: MemoDetail) => void
}

export function useMemoAutoSave(options: UseMemoAutoSaveOptions) {
  return useAutoSave<MemoDetail>({
    id: options.memoId,
    baseRevision: options.baseRevision,
    getContent: options.getContent,
    save: updateMemo,
    conflictCode: 'MEMO_REVISION_CONFLICT',
    onSaved: options.onSaved,
  })
}
