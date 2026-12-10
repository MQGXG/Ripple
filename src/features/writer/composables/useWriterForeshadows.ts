import { computed, ref } from 'vue'

import {
  createForeshadow,
  deleteForeshadow,
  listForeshadows,
  updateForeshadow,
  type CreateForeshadowDraft,
  type UpdateForeshadowDraft,
} from '@/features/writer/services/foreshadows'
import { toIpcError, type IpcError } from '@/services/ipc/invoke'
import type { Foreshadow, ForeshadowStatus } from '@/types/app'

export type ForeshadowFilter = 'all' | ForeshadowStatus

/** 伏笔面板状态：列表、状态筛选与本地同步。 */
export function useWriterForeshadows(workId: string) {
  const items = ref<Foreshadow[]>([])
  const filter = ref<ForeshadowFilter>('all')
  const query = ref('')
  const loading = ref(false)
  const error = ref<IpcError | null>(null)

  let requestId = 0

  const counts = computed<Record<ForeshadowFilter, number>>(() => {
    const result: Record<ForeshadowFilter, number> = {
      all: items.value.length,
      unplanted: 0,
      planted: 0,
      recovered: 0,
    }

    for (const item of items.value) result[item.status] += 1

    return result
  })

  const visibleItems = computed(() => {
    const keyword = query.value.trim().toLowerCase()
    const byStatus =
      filter.value === 'all' ? items.value : items.value.filter((item) => item.status === filter.value)

    if (!keyword) return byStatus

    return byStatus.filter(
      (item) =>
        item.title.toLowerCase().includes(keyword) ||
        item.description.toLowerCase().includes(keyword),
    )
  })

  async function load(): Promise<void> {
    if (!workId) return

    const current = ++requestId
    loading.value = true
    error.value = null

    try {
      const next = await listForeshadows(workId)
      if (current !== requestId) return
      items.value = next
    } catch (cause) {
      if (current !== requestId) return
      error.value = toIpcError(cause)
    } finally {
      if (current === requestId) loading.value = false
    }
  }

  function patch(item: Foreshadow): void {
    const index = items.value.findIndex((existing) => existing.id === item.id)

    if (index === -1) {
      items.value.push(item)
    } else {
      items.value[index] = item
    }

    items.value.sort(
      (a, b) => a.sortOrder - b.sortOrder || a.createdAt.localeCompare(b.createdAt),
    )
  }

  async function create(draft: Omit<CreateForeshadowDraft, 'workId'>): Promise<Foreshadow> {
    const created = await createForeshadow({ ...draft, workId })
    patch(created)
    return created
  }

  async function update(draft: UpdateForeshadowDraft): Promise<Foreshadow> {
    const updated = await updateForeshadow(draft)
    patch(updated)
    return updated
  }

  async function remove(id: string): Promise<void> {
    await deleteForeshadow(id)
    items.value = items.value.filter((item) => item.id !== id)
  }

  return {
    items,
    filter,
    query,
    loading,
    error,
    counts,
    visibleItems,
    load,
    create,
    update,
    remove,
  }
}
