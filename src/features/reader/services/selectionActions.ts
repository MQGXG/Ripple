export function normalizeSelectedSearchQuery(text: string, maxLength = 100): string {
  return text.trim().replace(/\s+/g, ' ').slice(0, maxLength)
}

export function formatCitation(quote: string, title: string, label?: string | null): string {
  const cleanQuote = quote.trim()
  const cleanTitle = title.trim() || '未知书籍'
  const cleanLabel = label?.trim()

  return `${cleanQuote}\n\n——《${cleanTitle}》${cleanLabel ? ` · ${cleanLabel}` : ''}`
}
