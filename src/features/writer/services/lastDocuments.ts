import { getSetting, setSetting, SettingsKeys } from '@/services/settings'

const STORAGE_KEY = SettingsKeys.writerLastDocument
export const MAX_LAST_DOCUMENTS = 200

interface ResumeDocumentCandidate {
  id: string
  updatedAt: string
  sortOrder: number
}

/** 解析 `{ [workId]: documentId }` 映射；非法内容一律视为空映射。 */
export function parseLastDocuments(raw: string | null): Record<string, string> {
  if (!raw) return {}

  try {
    const parsed: unknown = JSON.parse(raw)
    if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) return {}

    const result: Record<string, string> = {}
    for (const [workId, documentId] of Object.entries(parsed)) {
      if (workId && typeof documentId === 'string' && documentId) {
        result[workId] = documentId
      }
    }
    return result
  } catch {
    return {}
  }
}

export function recallLastDocument(workId: string): string | null {
  if (!workId) return null
  return parseLastDocuments(getSetting(STORAGE_KEY))[workId] ?? null
}

export function rememberLastDocument(workId: string, documentId: string): void {
  if (!workId || !documentId) return

  const map = parseLastDocuments(getSetting(STORAGE_KEY))
  // 先删除再写入，让最近使用的作品排在末尾；超过上限时移除最久未使用的条目。
  delete map[workId]
  map[workId] = documentId

  const keys = Object.keys(map)
  for (const stale of keys.slice(0, Math.max(0, keys.length - MAX_LAST_DOCUMENTS))) {
    delete map[stale]
  }

  setSetting(STORAGE_KEY, JSON.stringify(map))
}

/**
 * 进入作品时的章节恢复规则：
 * 1. 优先恢复该作品上次打开的、仍在活动章节列表中的章节；
 * 2. 没有记录或章节已不存在时，回退到最近更新的章节；
 * 3. 没有任何章节返回 null，由页面展示空状态。
 */
export function pickResumeDocument<T extends ResumeDocumentCandidate>(
  documents: T[],
  rememberedId: string | null,
): T | null {
  if (rememberedId) {
    const remembered = documents.find((document) => document.id === rememberedId)
    if (remembered) return remembered
  }

  return (
    [...documents].sort(
      (a, b) => b.updatedAt.localeCompare(a.updatedAt) || a.sortOrder - b.sortOrder,
    )[0] ?? null
  )
}
