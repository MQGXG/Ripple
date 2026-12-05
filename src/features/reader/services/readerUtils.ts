import type { NavItem } from 'epubjs'
import type { ReaderLocation, ReaderTocItem } from './readerTypes'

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
