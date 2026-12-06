import type { TermHighlight } from '@/types/app'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { TermHighlightListSchema, TermHighlightSchema } from '@/services/ipc/schemas'

interface HighlightRegistryLike {
  set: (name: string, highlight: unknown) => void
  delete: (name: string) => boolean
  keys: () => IterableIterator<string>
}

interface HighlightConstructor {
  new (...ranges: Range[]): unknown
}

interface HighlightWindow extends Window {
  CSS?: { highlights?: HighlightRegistryLike }
  Highlight?: HighlightConstructor
}

const HIGHLIGHT_PREFIX = 'ripple-term-'
const STYLE_ATTR = 'data-ripple-term-style'
const MAX_RANGES_PER_COLOR = 2_000

export interface TermHighlightApplyResult {
  ranges: number
  terms: number
}

function resolveTerms(groups: TermHighlight[]): Map<string, string> {
  const terms = new Map<string, string>()
  const ordered = [...groups].sort((left, right) => {
    if (left.bookId && !right.bookId) return -1
    if (!left.bookId && right.bookId) return 1
    return 0
  })

  for (const group of ordered) {
    for (const term of group.terms) {
      const trimmed = term.trim()

      if (!trimmed) continue

      const key = trimmed.toLowerCase()

      if (!terms.has(key)) {
        terms.set(key, group.color)
      }
    }
  }

  return terms
}

function termStyleRules(): string {
  const rootStyle = getComputedStyle(document.documentElement)
  const names = new Set<string>()

  for (let index = 0; index < rootStyle.length; index += 1) {
    const name = rootStyle.item(index)

    if (name.startsWith('--ripple-term-')) names.add(name)
  }

  return [...names]
    .map((name) => {
      const color = rootStyle.getPropertyValue(name).trim() || 'currentColor'
      const highlightName = name.replace('--ripple-term-', HIGHLIGHT_PREFIX)
      return `::highlight(${highlightName}) { color: ${color}; }`
    })
    .join('\n')
}

function ensureStyle(doc: Document): void {
  const existing = doc.querySelector<HTMLStyleElement>(`style[${STYLE_ATTR}]`)
  const rules = termStyleRules()

  if (existing) {
    if (existing.textContent !== rules) existing.textContent = rules
    return
  }

  const style = doc.createElement('style')
  style.setAttribute(STYLE_ATTR, 'true')
  style.textContent = rules
  ;(doc.head ?? doc.documentElement).append(style)
}

function clearRegistry(window: HighlightWindow): void {
  const registry = window.CSS?.highlights

  if (!registry) return

  for (const name of [...registry.keys()]) {
    if (name.startsWith(HIGHLIGHT_PREFIX)) {
      registry.delete(name)
    }
  }
}

function shouldSkip(parent: HTMLElement | null): boolean {
  if (!parent) return true

  if (['SCRIPT', 'STYLE', 'NOSCRIPT', 'TEXTAREA', 'OPTION', 'TITLE'].includes(parent.tagName)) {
    return true
  }

  return Boolean(parent.closest('[data-term-highlight-skip]'))
}

function resolveDocument(target: Document | HTMLElement): Document | null {
  if (target.nodeType === 9) return target as Document
  return target.ownerDocument
}

export function applyTermHighlights(
  target: Document | HTMLElement,
  groups: TermHighlight[],
): TermHighlightApplyResult {
  const doc = resolveDocument(target)

  if (!doc) return { ranges: 0, terms: 0 }

  const win = doc.defaultView as HighlightWindow | null

  if (!win?.CSS?.highlights || !win.Highlight) {
    return { ranges: 0, terms: 0 }
  }

  clearRegistry(win)

  const terms = resolveTerms(groups)

  if (terms.size === 0) {
    return { ranges: 0, terms: 0 }
  }

  ensureStyle(doc)

  const orderedTerms = [...terms.entries()].sort(
    ([left], [right]) => right.length - left.length,
  )
  const buckets = new Map<string, Range[]>()
  const walker = doc.createTreeWalker(target, NodeFilter.SHOW_TEXT)
  let node = walker.nextNode()
  let totalRanges = 0

  while (node) {
    const parent = node.parentElement
    const text = node.textContent ?? ''

    if (!shouldSkip(parent) && text.length > 0) {
      const lower = text.toLowerCase()
      const occupied: Array<[number, number]> = []

      for (const [term, color] of orderedTerms) {
        if (!lower.includes(term)) continue

        let from = 0

        while (from <= lower.length - term.length) {
          const start = lower.indexOf(term, from)

          if (start < 0) break

          const end = start + term.length
          const overlaps = occupied.some(
            ([occupiedStart, occupiedEnd]) => start < occupiedEnd && end > occupiedStart,
          )

          if (!overlaps) {
            const range = doc.createRange()
            range.setStart(node, start)
            range.setEnd(node, end)
            const bucket = buckets.get(color) ?? []

            if (bucket.length < MAX_RANGES_PER_COLOR) {
              bucket.push(range)
              buckets.set(color, bucket)
              occupied.push([start, end])
              totalRanges += 1
            }
          }

          from = end
        }
      }
    }

    node = walker.nextNode()
  }

  for (const [color, ranges] of buckets) {
    if (ranges.length === 0) continue

    win.CSS.highlights.set(
      `${HIGHLIGHT_PREFIX}${color}`,
      new win.Highlight(...ranges),
    )
  }

  return { ranges: totalRanges, terms: terms.size }
}

export function clearTermHighlights(target: Document | HTMLElement): void {
  const doc = resolveDocument(target)

  if (!doc) return

  const win = doc.defaultView as HighlightWindow | null

  if (!win) return

  clearRegistry(win)
}

export interface TermHighlightDraft {
  bookId?: string | null
  color: string
  terms: string[]
}

export async function listTermHighlights(bookId?: string): Promise<TermHighlight[]> {
  const raw = await invokeCommand<unknown>(Commands.termHighlightsList, {
    bookId: bookId ?? null,
  })

  return TermHighlightListSchema.parse(raw)
}

export async function createTermHighlight(draft: TermHighlightDraft): Promise<TermHighlight> {
  const raw = await invokeCommand<unknown>(Commands.termHighlightsCreate, {
    input: {
      bookId: draft.bookId ?? null,
      color: draft.color,
      terms: draft.terms,
    },
  })

  return TermHighlightSchema.parse(raw)
}

export async function updateTermHighlight(
  id: string,
  draft: TermHighlightDraft,
): Promise<TermHighlight> {
  const raw = await invokeCommand<unknown>(Commands.termHighlightsUpdate, {
    input: {
      id,
      bookId: draft.bookId ?? null,
      color: draft.color,
      terms: draft.terms,
    },
  })

  return TermHighlightSchema.parse(raw)
}

export async function deleteTermHighlight(id: string): Promise<void> {
  await invokeCommand<void>(Commands.termHighlightsDelete, { id })
}
