import { computed, ref, type Ref } from 'vue'

import { updateDocument } from '@/features/writer/services/documents'
import { toIpcError, type IpcError } from '@/services/ipc/invoke'
import type { DocumentDetail } from '@/types/app'

const DEBOUNCE_MS = 1000
const MAX_WAIT_MS = 5000

export type SaveStatus = 'idle' | 'dirty' | 'saving' | 'saved' | 'error' | 'conflict'

export interface UseWriterAutoSaveOptions {
  documentId: Ref<string | null>
  baseRevision: Ref<number>
  getContent: () => Record<string, unknown> | null
  onSaved: (document: DocumentDetail) => void
}

export function useWriterAutoSave(options: UseWriterAutoSaveOptions) {
  const isDirty = ref(false)
  const isSaving = ref(false)
  const lastSavedAt = ref<string | null>(null)
  const saveError = ref<IpcError | null>(null)
  const conflictRevision = ref<number | null>(null)
  const status = ref<SaveStatus>('idle')

  let editVersion = 0
  let debounceTimer: ReturnType<typeof setTimeout> | null = null
  let maxWaitTimer: ReturnType<typeof setTimeout> | null = null

  const statusLabel = computed(() => {
    switch (status.value) {
      case 'dirty':
        return '未保存'
      case 'saving':
        return '保存中…'
      case 'saved':
        return lastSavedAt.value ? `已保存 ${formatTime(lastSavedAt.value)}` : '已保存'
      case 'error':
        return '保存失败'
      case 'conflict':
        return '版本冲突'
      default:
        return ''
    }
  })

  function markDirty() {
    if (!options.documentId.value) return
    editVersion += 1
    isDirty.value = true
    saveError.value = null

    if (status.value === 'conflict') {
      return
    }

    status.value = 'dirty'
    schedule()
  }

  function schedule() {
    clearDebounce()
    debounceTimer = setTimeout(() => {
      void saveNow()
    }, DEBOUNCE_MS)

    if (!maxWaitTimer) {
      maxWaitTimer = setTimeout(() => {
        maxWaitTimer = null
        void saveNow()
      }, MAX_WAIT_MS)
    }
  }

  function clearTimers() {
    clearDebounce()
    if (maxWaitTimer) {
      clearTimeout(maxWaitTimer)
      maxWaitTimer = null
    }
  }

  function clearDebounce() {
    if (debounceTimer) {
      clearTimeout(debounceTimer)
      debounceTimer = null
    }
  }

  async function saveNow(): Promise<void> {
    clearDebounce()
    if (
      isSaving.value ||
      status.value === 'conflict' ||
      !options.documentId.value ||
      !isDirty.value
    ) {
      return
    }

    isSaving.value = true
    status.value = 'saving'

    try {
      while (isDirty.value && options.documentId.value) {
        const versionAtStart = editVersion
        const content = options.getContent()

        if (!content) {
          status.value = 'dirty'
          break
        }

        try {
          const saved = await updateDocument({
            id: options.documentId.value,
            baseRevision: options.baseRevision.value,
            contentJson: content,
          })

          options.baseRevision.value = saved.revision
          lastSavedAt.value = saved.updatedAt
          options.onSaved(saved)
          saveError.value = null
          conflictRevision.value = null

          if (editVersion === versionAtStart) {
            isDirty.value = false
            status.value = 'saved'
          }
        } catch (error) {
          const ipc = toIpcError(error)
          saveError.value = ipc
          isDirty.value = true

          if (ipc.code === 'DOCUMENT_REVISION_CONFLICT') {
            const currentRevision = readCurrentRevision(ipc)
            conflictRevision.value = currentRevision
            status.value = 'conflict'
          } else {
            status.value = 'error'
          }

          break
        }
      }
    } finally {
      isSaving.value = false
    }
  }

  async function flush(): Promise<void> {
    clearTimers()
    await saveNow()
  }

  function resetForDocument() {
    clearTimers()
    isDirty.value = false
    isSaving.value = false
    lastSavedAt.value = null
    saveError.value = null
    conflictRevision.value = null
    status.value = 'idle'
    editVersion = 0
  }

  function markClean() {
    isDirty.value = false
    status.value = 'idle'
  }

  function retry() {
    if (options.documentId.value && isDirty.value) {
      status.value = 'dirty'
      void saveNow()
    }
  }

  function dispose() {
    clearTimers()
  }

  return {
    isDirty,
    isSaving,
    lastSavedAt,
    saveError,
    conflictRevision,
    status,
    statusLabel,
    markDirty,
    saveNow,
    flush,
    resetForDocument,
    markClean,
    retry,
    dispose,
  }
}

function readCurrentRevision(error: IpcError): number | null {
  if (!error.details || typeof error.details !== 'object') return null
  const details = error.details as Record<string, unknown>
  return typeof details.currentRevision === 'number' ? details.currentRevision : null
}

function formatTime(value: string): string {
  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return ''
  return date.toLocaleTimeString('zh-CN', { hour: '2-digit', minute: '2-digit' })
}
