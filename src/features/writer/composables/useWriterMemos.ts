import { computed, ref } from 'vue'

import {
  deleteMemo,
  listMemos,
  purgeMemo,
  restoreMemo,
  type MemoListStatus,
} from '@/features/writer/services/memos'
import { toIpcError, type IpcError } from '@/services/ipc/invoke'
import type { MemoDetail, MemoSummary } from '@/types/app'

export const MEMO_PAGE_SIZE = 20

export type MemoPageItem = number | 'ellipsis'

/**
 * 备忘录列表状态：负责分页查询、回收站切换与列表内的增删改同步。
 * 详情加载与自动保存由页面配合 useMemoAutoSave 处理。
 */
export function useWriterMemos() {
  const memos = ref<MemoSummary[]>([])
  const total = ref(0)
  const page = ref(1)
  const pageSize = MEMO_PAGE_SIZE
  const status = ref<MemoListStatus>('active')
  const query = ref('')
  const loading = ref(false)
  const error = ref<IpcError | null>(null)

  const totalPages = computed(() => Math.max(1, Math.ceil(total.value / pageSize)))
  const hasPrev = computed(() => page.value > 1)
  const hasNext = computed(() => page.value < totalPages.value)
  const pageItems = computed<MemoPageItem[]>(() =>
    buildPageItems(page.value, totalPages.value),
  )

  let requestId = 0

  async function load(): Promise<void> {
    const current = ++requestId
    const requestedPage = page.value
    loading.value = true
    error.value = null

    try {
      const result = await listMemos({
        status: status.value,
        query: query.value,
        limit: pageSize,
        offset: (requestedPage - 1) * pageSize,
      })

      if (current !== requestId) return

      // 删除 / 过滤后当前页可能已越界，退到实际最后一页重新加载。
      const lastPage = Math.max(1, Math.ceil(result.total / pageSize))
      if (requestedPage > lastPage) {
        page.value = lastPage
        await load()
        return
      }

      memos.value = result.items
      total.value = result.total
    } catch (cause) {
      if (current !== requestId) return
      error.value = toIpcError(cause)
    } finally {
      if (current === requestId) {
        loading.value = false
      }
    }
  }

  async function setPage(next: number): Promise<void> {
    const clamped = Math.min(Math.max(1, Math.trunc(next)), totalPages.value)
    if (clamped === page.value) return
    page.value = clamped
    await load()
  }

  async function setStatus(next: MemoListStatus): Promise<void> {
    if (status.value === next) return
    status.value = next
    page.value = 1
    await load()
  }

  async function resetPageAndLoad(): Promise<void> {
    page.value = 1
    await load()
  }

  async function run(action: () => Promise<unknown>, stepBack = false): Promise<void> {
    error.value = null

    try {
      await action()
      if (stepBack && memos.value.length === 1 && page.value > 1) {
        page.value -= 1
      }
      await load()
    } catch (cause) {
      error.value = toIpcError(cause)
      throw cause
    }
  }

  function remove(id: string): Promise<void> {
    return run(() => deleteMemo(id), true)
  }

  async function restore(id: string): Promise<MemoDetail> {
    error.value = null

    try {
      const memo = await restoreMemo(id)
      if (memos.value.length === 1 && page.value > 1) {
        page.value -= 1
      }
      await load()
      return memo
    } catch (cause) {
      error.value = toIpcError(cause)
      throw cause
    }
  }

  function purge(id: string): Promise<void> {
    return run(() => purgeMemo(id), true)
  }

  /** 自动保存后同步列表标题与预览，不重新排序，避免编辑中的条目跳动。 */
  function patch(detail: MemoDetail): void {
    const index = memos.value.findIndex((memo) => memo.id === detail.id)
    if (index === -1) return

    memos.value[index] = {
      id: detail.id,
      title: detail.title,
      preview: detail.preview,
      wordCount: detail.wordCount,
      revision: detail.revision,
      createdAt: detail.createdAt,
      updatedAt: detail.updatedAt,
      deletedAt: detail.deletedAt,
    }
  }

  return {
    memos,
    total,
    page,
    pageSize,
    totalPages,
    hasPrev,
    hasNext,
    pageItems,
    status,
    query,
    loading,
    error,
    load,
    setPage,
    setStatus,
    resetPageAndLoad,
    remove,
    restore,
    purge,
    patch,
  }
}

function buildPageItems(current: number, last: number): MemoPageItem[] {
  if (last <= 7) {
    return Array.from({ length: last }, (_, index) => index + 1)
  }

  const items: MemoPageItem[] = [1]
  const start = Math.max(2, current - 1)
  const end = Math.min(last - 1, current + 1)

  if (start > 2) items.push('ellipsis')
  for (let page = start; page <= end; page += 1) items.push(page)
  if (end < last - 1) items.push('ellipsis')
  items.push(last)

  return items
}
