import type { ContentColorSettings, TermHighlight } from '@/types/app'
import { open, save } from '@/platform/dialog'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import {
  ContentColorSettingsSchema,
  TermHighlightExportResultSchema,
  TermHighlightImportResultSchema,
  TermHighlightListSchema,
  TermHighlightSchema,
} from '@/services/ipc/schemas'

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

const DEFAULT_SETTINGS: ContentColorSettings = {
  enabled: true,
  quote: true,
  bracket: true,
  punctuation: true,
  number: true,
  english: true,
  marker: true,
  quoteColor: 'cinnabar',
  bracketColor: 'azure',
  punctuationColor: 'teal',
  numberColor: 'amber',
  englishColor: 'indigo',
  markerColor: 'plum',
}

export const defaultContentColorSettings: ContentColorSettings = DEFAULT_SETTINGS

const CATEGORY_COLORS: Record<string, string> = {
  quote: 'cinnabar',
  bracket: 'azure',
  punctuation: 'teal',
  number: 'amber',
  english: 'indigo',
  marker: 'plum',
}

const CATEGORY_COLOR_KEYS: Record<string, keyof ContentColorSettings> = {
  quote: 'quoteColor',
  bracket: 'bracketColor',
  punctuation: 'punctuationColor',
  number: 'numberColor',
  english: 'englishColor',
  marker: 'markerColor',
}

const QUOTE_PAIRS: Array<[string, string]> = [
  ['“', '”'],
  ['‘', '’'],
  ['「', '」'],
  ['『', '』'],
  ['"', '"'],
]

const BRACKET_PAIRS: Array<[string, string]> = [
  ['（', '）'],
  ['(', ')'],
  ['【', '】'],
  ['[', ']'],
  ['《', '》'],
  ['〈', '〉'],
  ['{', '}'],
]

const PUNCTUATION_RE =
  /[\u3000-\u303f\uff00-\uffef，。！？；：、,.!?;:…—·"'“”‘’「」『』（）()【】[\]《》〈〉]/g
const NUMBER_RE = /\d+(?:\.\d+)?/g
const ENGLISH_RE = /[A-Za-z]+(?:['-][A-Za-z]+)*/g
const MARKER_RE = /[※★☆◆◇●○■□▲△#@]/g

export interface ContentColorApplyResult {
  ranges: number
  terms: number
  categories: Record<string, number>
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

/**
 * 术语色按「阅读页当前作用域」取，而不是固定读 :root。
 * 阅读页独立配色时 --ripple-term-* 挂在 [data-reader-theme] 的页面根节点上。
 */
function termStyleRules(colorSource: Element | null): string {
  const rootStyle = getComputedStyle(colorSource ?? document.documentElement)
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

function ensureStyle(doc: Document, colorSource: Element | null): void {
  const existing = doc.querySelector<HTMLStyleElement>(`style[${STYLE_ATTR}]`)
  const rules = termStyleRules(colorSource)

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

function addCrossNodeDelimitedRanges(
  doc: Document,
  target: Document | HTMLElement,
  settings: ContentColorSettings,
  buckets: Map<string, Range[]>,
): number {
  if (!settings.quote && !settings.bracket) return 0

  const nodes: Text[] = []
  const walker = doc.createTreeWalker(target, NodeFilter.SHOW_TEXT)
  let node = walker.nextNode()

  while (node) {
    if (node.nodeType === 3 && !shouldSkip(node.parentElement) && (node.textContent?.length ?? 0) > 0) {
      nodes.push(node as Text)
    }

    node = walker.nextNode()
  }

  if (nodes.length < 2) return 0

  const offsets: Array<{ node: Text; start: number; end: number }> = []
  let text = ''
  let cursor = 0

  for (const textNode of nodes) {
    const length = textNode.textContent?.length ?? 0
    offsets.push({ node: textNode, start: cursor, end: cursor + length })
    text += textNode.textContent ?? ''
    cursor += length
  }

  const locate = (offset: number): { node: Text; offset: number } | null => {
    for (const item of offsets) {
      if (offset <= item.end) {
        return { node: item.node, offset: Math.max(0, offset - item.start) }
      }
    }

    return null
  }

  let added = 0
  const categories: Array<[boolean, Array<[string, string]>, string]> = [
    [settings.quote, QUOTE_PAIRS, settings.quoteColor],
    [settings.bracket, BRACKET_PAIRS, settings.bracketColor],
  ]

  for (const [enabled, pairs, color] of categories) {
    if (!enabled) continue

    for (const [start, end] of findPairs(text, pairs)) {
      if (end - start > 500) continue

      const startPoint = locate(start)
      const endPoint = locate(end)

      if (!startPoint || !endPoint || startPoint.node === endPoint.node) continue

      const range = doc.createRange()
      range.setStart(startPoint.node, startPoint.offset)
      range.setEnd(endPoint.node, endPoint.offset)
      const bucket = buckets.get(color) ?? []

      if (bucket.length < MAX_RANGES_PER_COLOR) {
        bucket.push(range)
        buckets.set(color, bucket)
        added += 1
      }
    }
  }

  return added
}

function addRange(
  doc: Document,
  node: Node,
  start: number,
  end: number,
  color: string,
  occupied: Array<[number, number]>,
  buckets: Map<string, Range[]>,
): boolean {
  if (start >= end) return false

  const overlaps = occupied.some(
    ([occupiedStart, occupiedEnd]) => start < occupiedEnd && end > occupiedStart,
  )

  if (overlaps) return false

  const bucket = buckets.get(color) ?? []

  if (bucket.length >= MAX_RANGES_PER_COLOR) return false

  const range = doc.createRange()
  range.setStart(node, start)
  range.setEnd(node, end)
  bucket.push(range)
  buckets.set(color, bucket)
  occupied.push([start, end])

  return true
}

function addRangeGaps(
  doc: Document,
  node: Node,
  start: number,
  end: number,
  color: string,
  occupied: Array<[number, number]>,
  buckets: Map<string, Range[]>,
): number {
  const overlaps = occupied
    .filter(([occupiedStart, occupiedEnd]) => occupiedStart < end && occupiedEnd > start)
    .sort((left, right) => left[0] - right[0])
  const segments: Array<[number, number]> = []
  let cursor = start

  for (const [occupiedStart, occupiedEnd] of overlaps) {
    if (occupiedStart > cursor) {
      segments.push([cursor, Math.min(occupiedStart, end)])
    }

    cursor = Math.max(cursor, occupiedEnd)
  }

  if (cursor < end) segments.push([cursor, end])

  let added = 0

  for (const [segmentStart, segmentEnd] of segments) {
    if (addRange(doc, node, segmentStart, segmentEnd, color, occupied, buckets)) {
      added += 1
    }
  }

  return added
}

function findPairs(
  text: string,
  pairs: Array<[string, string]>,
): Array<[number, number]> {
  const matches: Array<[number, number]> = []

  for (const [open, close] of pairs) {
    let from = 0

    while (from < text.length) {
      const start = text.indexOf(open, from)

      if (start < 0) break

      const innerStart = start + open.length
      const end = text.indexOf(close, innerStart)

      if (end < 0) break

      if (end > innerStart) matches.push([innerStart, end])

      from = end + close.length
    }
  }

  return matches
}

function applyCategory(
  text: string,
  settings: boolean,
  matcher: (text: string, occupied: Array<[number, number]>) => Array<[number, number]>,
  occupied: Array<[number, number]>,
): Array<[number, number]> {
  if (!settings) return []

  return matcher(text, occupied)
}

function regexMatches(
  text: string,
  regex: RegExp,
  occupied: Array<[number, number]>,
): Array<[number, number]> {
  const matches: Array<[number, number]> = []
  regex.lastIndex = 0
  let match = regex.exec(text)

  while (match) {
    const start = match.index
    const end = start + match[0].length
    const overlaps = occupied.some(
      ([occupiedStart, occupiedEnd]) => start < occupiedEnd && end > occupiedStart,
    )

    if (!overlaps) matches.push([start, end])

    match = regex.exec(text)
  }

  return matches
}

export function applyContentColors(
  target: Document | HTMLElement,
  groups: TermHighlight[],
  settings: ContentColorSettings = DEFAULT_SETTINGS,
  colorSource: Element | null = null,
): ContentColorApplyResult {
  const doc = resolveDocument(target)

  if (!doc) return { ranges: 0, terms: 0, categories: {} }

  const win = doc.defaultView as HighlightWindow | null

  if (!win?.CSS?.highlights || !win.Highlight) {
    return { ranges: 0, terms: 0, categories: {} }
  }

  clearRegistry(win)

  if (!settings.enabled) {
    return { ranges: 0, terms: 0, categories: {} }
  }

  const terms = resolveTerms(groups)

  ensureStyle(doc, colorSource)

  const orderedTerms = [...terms.entries()].sort(
    ([left], [right]) => right.length - left.length,
  )
  const buckets = new Map<string, Range[]>()
  const categories: Record<string, number> = {}
  let totalRanges = addCrossNodeDelimitedRanges(doc, target, settings, buckets)
  if (totalRanges > 0) {
    categories.quote = totalRanges
  }
  const walker = doc.createTreeWalker(target, NodeFilter.SHOW_TEXT)
  let node = walker.nextNode()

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

          if (addRange(doc, node, start, end, color, occupied, buckets)) {
            totalRanges += 1
          }

          from = end
        }
      }

      const semantic: Array<[string, boolean, Array<[number, number]>]> = [
        [
          'punctuation',
          settings.punctuation,
          applyCategory(text, settings.punctuation, (value, used) => regexMatches(value, PUNCTUATION_RE, used), occupied),
        ],
        [
          'number',
          settings.number,
          applyCategory(text, settings.number, (value, used) => regexMatches(value, NUMBER_RE, used), occupied),
        ],
        [
          'english',
          settings.english,
          applyCategory(text, settings.english, (value, used) => regexMatches(value, ENGLISH_RE, used), occupied),
        ],
        [
          'marker',
          settings.marker,
          applyCategory(text, settings.marker, (value, used) => regexMatches(value, MARKER_RE, used), occupied),
        ],
        [
          'quote',
          settings.quote,
          applyCategory(text, settings.quote, (value) => findPairs(value, QUOTE_PAIRS), occupied),
        ],
        [
          'bracket',
          settings.bracket,
          applyCategory(text, settings.bracket, (value) => findPairs(value, BRACKET_PAIRS), occupied),
        ],
      ]

      for (const [category, enabled, matches] of semantic) {
        if (!enabled || matches.length === 0) continue
        const colorKey = CATEGORY_COLOR_KEYS[category]
        const color = colorKey
          ? String(settings[colorKey] ?? CATEGORY_COLORS[category] ?? 'teal')
          : CATEGORY_COLORS[category] ?? 'teal'
        let added = 0

        for (const [start, end] of matches) {
          const useGaps = category === 'quote' || category === 'bracket'
          const addedCount = useGaps
            ? addRangeGaps(doc, node, start, end, color, occupied, buckets)
            : addRange(doc, node, start, end, color, occupied, buckets)
              ? 1
              : 0

          added += addedCount
          totalRanges += addedCount
        }

        if (added > 0) {
          categories[category] = (categories[category] ?? 0) + added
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

  return { ranges: totalRanges, terms: terms.size, categories }
}

export function applyTermHighlights(
  target: Document | HTMLElement,
  groups: TermHighlight[],
): ContentColorApplyResult {
  return applyContentColors(target, groups, DEFAULT_SETTINGS)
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

export async function getContentColorSettings(): Promise<ContentColorSettings> {
  const raw = await invokeCommand<unknown>(Commands.contentColorSettingsGet)

  return ContentColorSettingsSchema.parse(raw)
}

export async function saveContentColorSettings(
  settings: ContentColorSettings,
): Promise<ContentColorSettings> {
  const raw = await invokeCommand<unknown>(Commands.contentColorSettingsSet, { settings })

  return ContentColorSettingsSchema.parse(raw)
}

export async function exportTermHighlights(): Promise<{ count: number; path: string } | null> {
  const date = new Date().toISOString().slice(0, 10)
  const path = await save({
    defaultPath: `观澜高亮词-${date}.json`,
    filters: [{ name: 'JSON', extensions: ['json'] }],
  })

  if (!path) return null

  const raw = await invokeCommand<unknown>(Commands.termHighlightsExport, {
    input: { path },
  })

  return TermHighlightExportResultSchema.parse(raw)
}

export async function importTermHighlights(): Promise<number | null> {
  const selected = await open({
    multiple: false,
    filters: [{ name: 'JSON', extensions: ['json'] }],
  })

  if (!selected || Array.isArray(selected)) return null

  const raw = await invokeCommand<unknown>(Commands.termHighlightsImport, {
    input: { path: selected },
  })

  return TermHighlightImportResultSchema.parse(raw).imported
}
