import type {
  MarkdownBlock,
  MarkdownListItem,
  MarkdownRun,
  MarkdownRunStyle,
  MarkdownTableRow,
} from './markdownReader'

export interface MarkdownHighlightRange {
  start: number
  end: number
  color: string
}

export interface MarkdownSearchRange {
  start: number
  end: number
}

export interface MarkdownSegment {
  text: string
  start: number
  end: number
  style: MarkdownRunStyle
  placeholder: boolean
  kind: MarkdownRun['kind']
  color: string | null
  search: boolean
}

export interface RenderedHeadingBlock {
  type: 'heading'
  level: number
  segments: MarkdownSegment[]
  start: number
  end: number
}

export interface RenderedParagraphBlock {
  type: 'paragraph'
  segments: MarkdownSegment[]
  start: number
  end: number
}

export interface RenderedCodeBlock {
  type: 'code'
  language: string
  segments: MarkdownSegment[]
  start: number
  end: number
}

export interface RenderedListItem {
  segments: MarkdownSegment[]
  children: RenderedBlock[]
  marker: string
  task: boolean
  checked: boolean
  start: number
  end: number
}

export interface RenderedListBlock {
  type: 'list'
  ordered: boolean
  startNumber: number
  items: RenderedListItem[]
  start: number
  end: number
}

export interface RenderedTableRow {
  cells: MarkdownSegment[][]
  start: number
  end: number
}

export interface RenderedTableBlock {
  type: 'table'
  header: RenderedTableRow | null
  rows: RenderedTableRow[]
  start: number
  end: number
}

export interface RenderedQuoteBlock {
  type: 'quote'
  blocks: RenderedBlock[]
  start: number
  end: number
}

export interface RenderedRuleBlock {
  type: 'hr'
  start: number
  end: number
}

export type RenderedBlock =
  | RenderedHeadingBlock
  | RenderedParagraphBlock
  | RenderedCodeBlock
  | RenderedListBlock
  | RenderedTableBlock
  | RenderedQuoteBlock
  | RenderedRuleBlock

/**
 * 把解析出的 Markdown 块转换成带高亮 / 搜索片段的渲染块。
 *
 * 每个可见片段都保留原文偏移，渲染层用 `data-run-start` 把 DOM 选区
 * 还原成原文字符偏移，保证标注与搜索定位不受 Markdown 标记影响。
 */
export function renderMarkdownBlocks(
  blocks: MarkdownBlock[],
  highlights: MarkdownHighlightRange[],
  searchRange: MarkdownSearchRange | null,
): RenderedBlock[] {
  return blocks.map((block) => renderBlock(block, highlights, searchRange))
}

function renderBlock(
  block: MarkdownBlock,
  highlights: MarkdownHighlightRange[],
  searchRange: MarkdownSearchRange | null,
): RenderedBlock {
  switch (block.type) {
    case 'heading':
      return {
        type: 'heading',
        level: block.level,
        segments: renderRuns(block.runs, highlights, searchRange),
        start: block.start,
        end: block.end,
      }
    case 'paragraph':
      return {
        type: 'paragraph',
        segments: renderRuns(block.runs, highlights, searchRange),
        start: block.start,
        end: block.end,
      }
    case 'code':
      return {
        type: 'code',
        language: block.language,
        segments: renderRuns(block.runs, highlights, searchRange),
        start: block.start,
        end: block.end,
      }
    case 'list':
      return {
        type: 'list',
        ordered: block.ordered,
        startNumber: block.startNumber,
        items: block.items.map((item) => renderListItem(item, highlights, searchRange)),
        start: block.start,
        end: block.end,
      }
    case 'table':
      return {
        type: 'table',
        header: block.header ? renderTableRow(block.header, highlights, searchRange) : null,
        rows: block.rows.map((row) => renderTableRow(row, highlights, searchRange)),
        start: block.start,
        end: block.end,
      }
    case 'quote':
      return {
        type: 'quote',
        blocks: block.blocks.map((child) => renderBlock(child, highlights, searchRange)),
        start: block.start,
        end: block.end,
      }
    case 'hr':
      return { type: 'hr', start: block.start, end: block.end }
  }
}

function renderListItem(
  item: MarkdownListItem,
  highlights: MarkdownHighlightRange[],
  searchRange: MarkdownSearchRange | null,
): RenderedListItem {
  return {
    segments: renderRuns(item.runs, highlights, searchRange),
    children: item.children.map((child) => renderBlock(child, highlights, searchRange)),
    marker: item.marker,
    task: item.task,
    checked: item.checked,
    start: item.start,
    end: item.end,
  }
}

function renderTableRow(
  row: MarkdownTableRow,
  highlights: MarkdownHighlightRange[],
  searchRange: MarkdownSearchRange | null,
): RenderedTableRow {
  return {
    cells: row.cells.map((cell) => renderRuns(cell.runs, highlights, searchRange)),
    start: row.start,
    end: row.end,
  }
}

function renderRuns(
  runs: MarkdownRun[],
  highlights: MarkdownHighlightRange[],
  searchRange: MarkdownSearchRange | null,
): MarkdownSegment[] {
  const segments: MarkdownSegment[] = []

  for (const run of runs) {
    segments.push(...renderRun(run, highlights, searchRange))
  }

  return segments
}

function renderRun(
  run: MarkdownRun,
  highlights: MarkdownHighlightRange[],
  searchRange: MarkdownSearchRange | null,
): MarkdownSegment[] {
  if (run.placeholder || run.kind === 'break' || run.start >= run.end) {
    return [
      {
        text: run.text,
        start: run.start,
        end: run.end,
        style: run.style,
        placeholder: true,
        kind: run.kind,
        color: null,
        search: false,
      },
    ]
  }

  const boundaries = new Set([run.start, run.end])

  for (const highlight of highlights) {
    const start = Math.max(run.start, highlight.start)
    const end = Math.min(run.end, highlight.end)

    if (start < end) {
      boundaries.add(start)
      boundaries.add(end)
    }
  }

  if (searchRange) {
    const start = Math.max(run.start, searchRange.start)
    const end = Math.min(run.end, searchRange.end)

    if (start < end) {
      boundaries.add(start)
      boundaries.add(end)
    }
  }

  const points = [...boundaries].sort((a, b) => a - b)
  const segments: MarkdownSegment[] = []

  for (let index = 0; index < points.length - 1; index += 1) {
    const start = points[index]!
    const end = points[index + 1]!
    const text = run.text.slice(start - run.start, end - run.start)

    if (!text) continue

    const search = Boolean(searchRange && searchRange.start <= start && searchRange.end >= end)
    const color = search
      ? null
      : (highlights.find((highlight) => highlight.start <= start && highlight.end >= end)?.color ??
        null)

    segments.push({
      text,
      start,
      end,
      style: run.style,
      placeholder: false,
      kind: run.kind,
      color,
      search,
    })
  }

  return segments
}
