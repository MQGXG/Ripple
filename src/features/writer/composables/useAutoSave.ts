import { computed, ref, type Ref } from 'vue'

import { toIpcError, type IpcError } from '@/services/ipc/invoke'

const DEBOUNCE_MS = 1000
const MAX_WAIT_MS = 5000

export type SaveStatus = 'idle' | 'dirty' | 'saving' | 'saved' | 'error' | 'conflict'

export interface AutoSaveResult {
  revision: number
  updatedAt: string
}

export interface AutoSaveSaveInput {
  id: string
  baseRevision: number
  contentJson: Record<string, unknown>
}

export interface UseAutoSaveOptions<TDetail extends AutoSaveResult> {
  id: Ref<string | null>
  baseRevision: Ref<number>
  getContent: () => Record<string, unknown> | null
  save: (input: AutoSaveSaveInput) => Promise<TDetail>
  /** 该实体乐观锁冲突的错误码，例如 DOCUMENT_REVISION_CONFLICT。 */
  conflictCode: string
  onSaved: (detail: TDetail) => void
}

/**
 * 乐观锁 + 防抖 + 串行保存的通用核心。
 * 文档与备忘录共用同一套并发语义，避免两份容易漂移的保存实现。
 */
export function useAutoSave<TDetail extends AutoSaveResult>(
  options: UseAutoSaveOptions<TDetail>,
) {
  const isDirty = ref(false)
  const isSaving = ref(false)
  const lastSavedAt = ref<string | null>(null)
  const saveError = ref<IpcError | null>(null)
  const conflictRevision = ref<number | null>(null)
  const status = ref<SaveStatus>('idle')

  let editVersion = 0
  // 实体切换时递增；旧实体的在途请求返回后必须丢弃，不能写入新实体状态。
  let generation = 0
  let inFlight: Promise<void> | null = null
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
    if (!options.id.value) return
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

    // 已有保存在途时先等它结束，避免 flush / 关窗在请求完成前就返回。
    // 用 while 是因为等待期间可能又有新的保存启动。
    while (inFlight) {
      await inFlight
    }

    if (status.value === 'conflict' || !options.id.value || !isDirty.value) {
      return
    }

    const runGeneration = generation
    const promise = runSaveLoop(runGeneration)
    inFlight = promise

    try {
      await promise
    } finally {
      if (inFlight === promise) {
        inFlight = null
      }
    }
  }

  async function runSaveLoop(runGeneration: number): Promise<void> {
    isSaving.value = true
    status.value = 'saving'

    try {
      while (isDirty.value && options.id.value && runGeneration === generation) {
        const versionAtStart = editVersion
        const id = options.id.value
        const content = options.getContent()

        if (!content) {
          status.value = 'dirty'
          break
        }

        try {
          const saved = await options.save({
            id,
            baseRevision: options.baseRevision.value,
            contentJson: content,
          })

          // 请求期间切换了实体：结果属于旧实体，丢弃。
          if (runGeneration !== generation) {
            return
          }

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
          if (runGeneration !== generation) {
            return
          }

          const ipc = toIpcError(error)
          saveError.value = ipc
          isDirty.value = true

          if (ipc.code === options.conflictCode) {
            conflictRevision.value = readCurrentRevision(ipc)
            status.value = 'conflict'
          } else {
            status.value = 'error'
          }

          break
        }
      }
    } finally {
      // 旧 generation 的 finally 不能把新实体的 isSaving 改回 false。
      if (runGeneration === generation) {
        isSaving.value = false
      }
    }
  }

  async function flush(): Promise<void> {
    clearTimers()
    await saveNow()
  }

  function resetForDocument() {
    generation += 1
    inFlight = null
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
    if (options.id.value && isDirty.value) {
      status.value = 'dirty'
      void saveNow()
    }
  }

  function dispose() {
    generation += 1
    inFlight = null
    clearTimers()
    isSaving.value = false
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
