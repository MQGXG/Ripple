import { computed, ref } from 'vue'

import { getSetting, setSetting, SettingsKeys } from '@/services/settings'

const STORAGE_KEY = SettingsKeys.writerSidebarFolds

/** 过滤损坏或重复的折叠 ID，并限制数量，避免设置无限增长。 */
export function normalizeFoldIds(raw: unknown): string[] {
  if (!Array.isArray(raw)) return []

  const ids = raw.filter((item): item is string => typeof item === 'string' && item.length > 0)

  return [...new Set(ids)].slice(0, 500)
}

function loadFoldIds(): string[] {
  try {
    const stored = getSetting(STORAGE_KEY)
    return stored ? normalizeFoldIds(JSON.parse(stored)) : []
  } catch {
    return []
  }
}

/**
 * 记录用户手动折叠的文件夹。默认全部展开，只保存“已折叠”的 ID，
 * 新建文件夹无需额外处理。
 */
export function useWriterSidebarFolds() {
  const collapsedIds = ref<string[]>(loadFoldIds())
  const collapsed = computed(() => new Set(collapsedIds.value))

  function isCollapsed(id: string): boolean {
    return collapsed.value.has(id)
  }

  function toggle(id: string): void {
    const next = new Set(collapsed.value)

    if (next.has(id)) {
      next.delete(id)
    } else {
      next.add(id)
    }

    collapsedIds.value = [...next]
    persist()
  }

  function expandAll(): void {
    collapsedIds.value = []
    persist()
  }

  function persist(): void {
    try {
      setSetting(STORAGE_KEY, JSON.stringify(collapsedIds.value))
    } catch {
      // 折叠状态写入失败不阻断目录使用。
    }
  }

  return { collapsedIds, isCollapsed, toggle, expandAll }
}
