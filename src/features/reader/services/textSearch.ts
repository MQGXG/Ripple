export interface TextMatch {
  offset: number
  length: number
}

/**
 * 在纯文本中做大小写不敏感查找。返回的偏移是原文偏移，供 locator 与滚动使用。
 */
export function findTextMatches(text: string, query: string, limit = 200): TextMatch[] {
  const needle = query.trim().toLowerCase()

  if (!needle || limit <= 0) return []

  const haystack = text.toLowerCase()
  const matches: TextMatch[] = []
  let from = 0

  while (matches.length < limit) {
    const index = haystack.indexOf(needle, from)

    if (index < 0) break

    matches.push({ offset: index, length: needle.length })
    from = index + Math.max(1, needle.length)
  }

  return matches
}

/** 从命中位置截取摘要，尽量保留命中词前后的上下文。 */
export function makeSnippet(text: string, offset: number, length: number, radius = 32): string {
  const start = Math.max(0, offset - radius)
  const end = Math.min(text.length, offset + length + radius)
  const prefix = start > 0 ? '…' : ''
  const suffix = end < text.length ? '…' : ''

  return `${prefix}${text.slice(start, end).replace(/\s+/g, ' ').trim()}${suffix}`
}
