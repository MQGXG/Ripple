import type { NavItem } from 'epubjs'
import type { ReaderLocation, ReaderLocator, ReaderTocItem } from './readerTypes'

export function flattenToc(
  items: NavItem[],
  level = 0,
  output: ReaderTocItem[] = [],
): ReaderTocItem[] {
  for (const item of items) {
    const label = item.label?.trim() ?? ''

    if (item.href) {
      output.push({
        id: item.id || `${level}-${output.length}`,
        label: label || item.href,
        href: item.href,
        level,
      })
    }

    if (item.subitems?.length) {
      flattenToc(item.subitems, level + 1, output)
    }
  }

  return output
}

export function clampPercentage(value: number): number {
  if (!Number.isFinite(value)) return 0
  return Math.min(1, Math.max(0, value))
}

export function pdfProgress(page: number, pageCount: number): number {
  if (pageCount <= 0) return 0
  if (pageCount === 1) return 1
  return clampPercentage((page - 1) / (pageCount - 1))
}

/**
 * PDF 大纲的 href 存的是目标页码。取最后一个页码不超过当前页的条目作为高亮项。
 */
export function findActivePdfTocId(items: ReaderTocItem[], page: number): string | null {
  let active: string | null = null

  for (const item of items) {
    const itemPage = Number.parseInt(item.href, 10)

    if (Number.isFinite(itemPage) && itemPage <= page) {
      active = item.id
    }
  }

  return active
}

export interface EpubLocationLike {
  start?: {
    cfi?: string
    href?: string
    percentage?: number
  }
}

export function toReaderLocation(
  location: EpubLocationLike | null | undefined,
  percentageOverride?: number,
): ReaderLocation | null {
  const start = location?.start

  if (!start?.cfi) return null

  return {
    locator: {
      type: 'epub',
      cfi: start.cfi,
      href: start.href,
    },
    percentage: clampPercentage(percentageOverride ?? start.percentage ?? 0),
  }
}

/**
 * 解析 `reading_progress.locator_json`。未知或损坏的定位返回 null，
 * 阅读器从头开始而不是报错。
 */
export function parseReaderLocator(raw: string): ReaderLocator | null {
  try {
    const value = JSON.parse(raw) as {
      type?: unknown
      cfi?: unknown
      href?: unknown
      chapter?: unknown
      offset?: unknown
      length?: unknown
      page?: unknown
      start?: unknown
    }

    if (value.type === 'epub' && typeof value.cfi === 'string' && value.cfi.length > 0) {
      return {
        type: 'epub',
        cfi: value.cfi,
        href: typeof value.href === 'string' ? value.href : undefined,
      }
    }

    if (
      value.type === 'text' &&
      typeof value.chapter === 'number' &&
      Number.isInteger(value.chapter) &&
      typeof value.offset === 'number'
    ) {
      return {
        type: 'text',
        chapter: value.chapter,
        offset: value.offset,
        length: typeof value.length === 'number' ? value.length : undefined,
      }
    }

    if (
      value.type === 'pdf' &&
      typeof value.page === 'number' &&
      Number.isInteger(value.page) &&
      value.page >= 1
    ) {
      return {
        type: 'pdf',
        page: value.page,
        start:
          typeof value.start === 'number' && Number.isFinite(value.start) && value.start >= 0
            ? value.start
            : undefined,
        length:
          typeof value.length === 'number' && Number.isFinite(value.length) && value.length > 0
            ? value.length
            : undefined,
      }
    }
  } catch {
    // 忽略损坏的定位数据。
  }

  return null
}
