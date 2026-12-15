/**
 * 阅读器用的轻量 Markdown 解析。
 *
 * 与写作区的 TipTap 渲染不同，阅读器的高亮、摘录、搜索与进度全部按
 * 「章节内原文字符偏移」存储，因此这里输出的每个可见文本片段都必须携带
 * 原文 start / end，渲染时才能按偏移精确切分。
 *
 * 只解析阅读需要的常用语法，不引入新依赖，也不执行任何内联 HTML。
 */

export interface MarkdownRunStyle {
  bold: boolean
  italic: boolean
  strike: boolean
  code: boolean
  link: boolean
}

export interface MarkdownRun {
  /** 可见文本；`break` 为空串，图片为占位文案。 */
  text: string
  /** 原文起始偏移（相对当前章节内容）。 */
  start: number
  /** 原文结束偏移，不含。 */
  end: number
  style: MarkdownRunStyle
  /** `text` 不是原文子串（图片占位、软换行），不参与选区与高亮。 */
  placeholder: boolean
  kind: 'text' | 'code' | 'image' | 'break'
}

export interface MarkdownTableCell {
  runs: MarkdownRun[]
  start: number
  end: number
}

export interface MarkdownTableRow {
  cells: MarkdownTableCell[]
  start: number
  end: number
}

export interface MarkdownListItem {
  runs: MarkdownRun[]
  children: MarkdownBlock[]
  marker: string
  task: boolean
  checked: boolean
  start: number
  end: number
}

export interface MarkdownHeadingBlock {
  type: 'heading'
  level: number
  runs: MarkdownRun[]
  start: number
  end: number
}

export interface MarkdownParagraphBlock {
  type: 'paragraph'
  runs: MarkdownRun[]
  start: number
  end: number
}

export interface MarkdownCodeBlock {
  type: 'code'
  language: string
  runs: MarkdownRun[]
  start: number
  end: number
}

export interface MarkdownListBlock {
  type: 'list'
  ordered: boolean
  startNumber: number
  items: MarkdownListItem[]
  start: number
  end: number
}

export interface MarkdownTableBlock {
  type: 'table'
  header: MarkdownTableRow | null
  rows: MarkdownTableRow[]
  start: number
  end: number
}

export interface MarkdownQuoteBlock {
  type: 'quote'
  blocks: MarkdownBlock[]
  start: number
  end: number
}

export interface MarkdownRuleBlock {
  type: 'hr'
  start: number
  end: number
}

export type MarkdownBlock =
  | MarkdownHeadingBlock
  | MarkdownParagraphBlock
  | MarkdownCodeBlock
  | MarkdownListBlock
  | MarkdownTableBlock
  | MarkdownQuoteBlock
  | MarkdownRuleBlock

interface SourceLine {
  text: string
  start: number
  end: number
}

const EMPTY_STYLE: MarkdownRunStyle = {
  bold: false,
  italic: false,
  strike: false,
  code: false,
  link: false,
}

const ATX_HEADING = /^( {0,3})(#{1,6})([ \t]+)(.*)$/
const FENCE = /^( {0,3})(`{3,}|~{3,})(.*)$/
const THEMATIC_BREAK = /^ {0,3}(?:(?:\*[ \t]*){3,}|(?:-[ \t]*){3,}|(?:_[ \t]*){3,})$/
const QUOTE_LINE = /^ {0,3}>[ \t]?(.*)$/
const LIST_ITEM = /^( {0,3})([-*+]|\d{1,9}[.)])([ \t]+)(.*)$/
const TASK_PREFIX = /^\[([ xX])\][ \t]+/
const TABLE_DELIMITER = /^\|?[ \t]*:?-+:?[ \t]*(\|[ \t]*:?-+:?[ \t]*)*\|?$/
const ESCAPABLE = /[!-/:-@[-`{-~]/

export function parseMarkdownBlocks(source: string): MarkdownBlock[] {
  return parseBlocks(splitSourceLines(source))
}

/** 解析任意层级 ATX 标题，供章节拆分统计层级使用。 */
export function parseMarkdownHeading(line: string): { level: number; title: string } | null {
  const match = ATX_HEADING.exec(line)

  if (!match) return null

  const title = stripInlineMarkers(cleanHeadingText(match[4]!))

  if (!title) return null

  return { level: match[2]!.length, title }
}

/** Markdown 章节标题：一级与二级标题，`#` 与文字之间必须有空白。 */
export function markdownHeadingTitle(line: string): string | null {
  const heading = parseMarkdownHeading(line)

  if (!heading || heading.level > 2) return null

  return heading.title
}

/** 去掉标题里的行内标记，只用于目录标题。 */
export function stripInlineMarkers(value: string): string {
  return value
    .replace(/!\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/(`+)([^`]*)\1/g, '$2')
    .replace(/(\*\*|__)(.*?)\1/g, '$2')
    .replace(/(\*|_)(.*?)\1/g, '$2')
    .replace(/~~(.*?)~~/g, '$1')
    .trim()
}

function splitSourceLines(source: string): SourceLine[] {
  const lines: SourceLine[] = []
  let start = 0

  while (start <= source.length) {
    let end = source.indexOf('\n', start)

    if (end < 0) end = source.length

    lines.push({ text: source.slice(start, end), start, end })

    if (end === source.length) break

    start = end + 1
  }

  return lines
}

function cleanHeadingText(value: string): string {
  return value.replace(/[ \t]+#+[ \t]*$/, '').trim()
}

function isBlank(line: SourceLine): boolean {
  return line.text.trim() === ''
}

function leadingSpaces(value: string): number {
  const match = /^[ \t]*/.exec(value)
  return match ? match[0].length : 0
}

function isThematicBreak(line: SourceLine): boolean {
  return THEMATIC_BREAK.test(line.text)
}

function fenceMatch(line: SourceLine): RegExpExecArray | null {
  const match = FENCE.exec(line.text)

  if (!match) return null

  // 反引号围栏的 info string 不能含反引号。
  if (match[2]!.startsWith('`') && match[3]!.includes('`')) return null

  return match
}

function isTableDelimiter(line: SourceLine): boolean {
  const value = line.text.trim()

  if (!value.includes('|')) return false

  return TABLE_DELIMITER.test(value)
}

function startsBlock(lines: SourceLine[], index: number): boolean {
  const line = lines[index]!

  if (!line) return false

  if (isBlank(line)) return true
  if (fenceMatch(line)) return true
  if (ATX_HEADING.test(line.text)) return true
  if (isThematicBreak(line)) return true
  if (QUOTE_LINE.test(line.text)) return true
  if (LIST_ITEM.test(line.text)) return true

  if (line.text.includes('|') && isTableDelimiter(lines[index + 1] ?? line)) return true

  return false
}

function parseBlocks(lines: SourceLine[]): MarkdownBlock[] {
  const blocks: MarkdownBlock[] = []
  let index = 0

  while (index < lines.length) {
    const line = lines[index]!

    if (isBlank(line)) {
      index += 1
      continue
    }

    const fence = fenceMatch(line)

    if (fence) {
      const parsed = parseFence(lines, index, fence)
      blocks.push(parsed.block)
      index = parsed.next
      continue
    }

    const heading = ATX_HEADING.exec(line.text)

    if (heading) {
      const contentStart = line.start + heading[1]!.length + heading[2]!.length + heading[3]!.length
      const content = heading[4]!

      blocks.push({
        type: 'heading',
        level: heading[2]!.length,
        runs: parseInline(content, contentStart, EMPTY_STYLE),
        start: line.start,
        end: line.end,
      })
      index += 1
      continue
    }

    if (isThematicBreak(line)) {
      blocks.push({ type: 'hr', start: line.start, end: line.end })
      index += 1
      continue
    }

    if (QUOTE_LINE.test(line.text)) {
      const parsed = parseQuote(lines, index)
      blocks.push(parsed.block)
      index = parsed.next
      continue
    }

    if (LIST_ITEM.test(line.text)) {
      const parsed = parseList(lines, index)
      blocks.push(parsed.block)
      index = parsed.next
      continue
    }

    if (line.text.includes('|') && isTableDelimiter(lines[index + 1] ?? line)) {
      const parsed = parseTable(lines, index)
      blocks.push(parsed.block)
      index = parsed.next
      continue
    }

    const parsed = parseParagraph(lines, index)
    blocks.push(parsed.block)
    index = parsed.next
  }

  return blocks
}

function parseFence(
  lines: SourceLine[],
  index: number,
  fence: RegExpExecArray,
): { block: MarkdownCodeBlock; next: number } {
  const marker = fence[2]!
  const language = fence[3]!.trim().split(/\s+/)[0] ?? ''
  const openLine = lines[index]!
  const contentLines: SourceLine[] = []
  let cursor = index + 1

  while (cursor < lines.length) {
    const line = lines[cursor]!
    const trimmed = line.text.trim()

    if (trimmed.startsWith(marker[0]!.repeat(marker.length)) && trimmed.length >= marker.length) {
      cursor += 1
      break
    }

    contentLines.push(line)
    cursor += 1
  }

  const contentStart = contentLines[0]?.start ?? openLine.end
  const contentEnd = contentLines[contentLines.length - 1]?.end ?? contentStart
  const code = contentLines.map((line) => line.text).join('\n')
  const runs: MarkdownRun[] =
    code.length > 0
      ? [
          {
            text: code,
            start: contentStart,
            end: contentEnd,
            style: { ...EMPTY_STYLE, code: true },
            placeholder: false,
            kind: 'code',
          },
        ]
      : []

  return {
    block: {
      type: 'code',
      language,
      runs,
      start: openLine.start,
      end: contentEnd,
    },
    next: cursor,
  }
}

function parseQuote(
  lines: SourceLine[],
  index: number,
): { block: MarkdownQuoteBlock; next: number } {
  const inner: SourceLine[] = []
  const start = lines[index]!.start
  let end = lines[index]!.end
  let cursor = index

  while (cursor < lines.length) {
    const line = lines[cursor]!
    const match = QUOTE_LINE.exec(line.text)

    if (!match) break

    const prefixLength = line.text.length - match[1]!.length
    inner.push({
      text: match[1]!,
      start: line.start + prefixLength,
      end: line.end,
    })
    end = line.end
    cursor += 1
  }

  return {
    block: { type: 'quote', blocks: parseBlocks(inner), start, end },
    next: cursor,
  }
}

function parseList(lines: SourceLine[], index: number): { block: MarkdownListBlock; next: number } {
  const first = LIST_ITEM.exec(lines[index]!.text)!
  const ordered = /\d/.test(first[2]!)
  const startNumber = ordered ? Number.parseInt(first[2]!, 10) : 1
  const start = lines[index]!.start
  const items: MarkdownListItem[] = []
  let cursor = index
  let end = lines[index]!.end

  while (cursor < lines.length) {
    const line = lines[cursor]!
    const match = LIST_ITEM.exec(line.text)

    if (!match || /\d/.test(match[2]!) !== ordered) break

    const marker = match[2]!
    const contentColumn = match[1]!.length + marker.length + match[3]!.length
    const itemLines: SourceLine[] = [
      {
        text: match[4]!,
        start: line.start + contentColumn,
        end: line.end,
      },
    ]
    const itemStart = line.start
    let itemEnd = line.end
    cursor += 1

    while (cursor < lines.length) {
      const nextLine = lines[cursor]!

      if (isBlank(nextLine)) {
        const following = lines[cursor + 1]
        const followingMatch = following ? LIST_ITEM.exec(following.text) : null

        // 空行后仍是同级列表项，则列表继续；否则结束。
        if (followingMatch && /\d/.test(followingMatch[2]!) === ordered) break

        cursor += 1
        break
      }

      const nested = LIST_ITEM.exec(nextLine.text)

      if (nested && nested[1]!.length <= first[1]!.length) break

      if (!nested && leadingSpaces(nextLine.text) === 0) break

      const indent = Math.min(leadingSpaces(nextLine.text), contentColumn)
      itemLines.push({
        text: nextLine.text.slice(indent),
        start: nextLine.start + indent,
        end: nextLine.end,
      })
      itemEnd = nextLine.end
      cursor += 1
    }

    const taskMatch = TASK_PREFIX.exec(itemLines[0]!.text)
    let task = false
    let checked = false

    if (taskMatch) {
      task = true
      checked = taskMatch[1]!.toLowerCase() === 'x'
      itemLines[0] = {
        text: itemLines[0]!.text.slice(taskMatch[0].length),
        start: itemLines[0]!.start + taskMatch[0].length,
        end: itemLines[0]!.end,
      }
    }

    const childBlocks = parseBlocks(itemLines)
    const firstParagraph = childBlocks[0]?.type === 'paragraph' ? childBlocks[0] : null

    items.push({
      runs: firstParagraph ? firstParagraph.runs : [],
      children: firstParagraph ? childBlocks.slice(1) : childBlocks,
      marker,
      task,
      checked,
      start: itemStart,
      end: itemEnd,
    })
    end = itemEnd

    const next = lines[cursor]
    const nextMatch = next ? LIST_ITEM.exec(next.text) : null

    if (next && nextMatch && /\d/.test(nextMatch[2]!) === ordered) {
      continue
    }

    if (next && !isBlank(next) && leadingSpaces(next.text) > first[1]!.length) {
      continue
    }

    break
  }

  return {
    block: { type: 'list', ordered, startNumber, items, start, end },
    next: cursor,
  }
}

function parseTable(
  lines: SourceLine[],
  index: number,
): { block: MarkdownTableBlock; next: number } {
  const headerLine = lines[index]!
  const delimiterLine = lines[index + 1]!
  const headerCells = splitTableCells(headerLine)
  const columns = Math.max(headerCells.length, splitTableCells(delimiterLine).length)
  const header: MarkdownTableRow = {
    cells: padCells(headerCells, columns, headerLine),
    start: headerLine.start,
    end: headerLine.end,
  }
  const rows: MarkdownTableRow[] = []
  let cursor = index + 2
  let end = delimiterLine.end

  while (cursor < lines.length) {
    const line = lines[cursor]!

    if (isBlank(line) || !line.text.includes('|')) break
    if (fenceMatch(line) || ATX_HEADING.test(line.text) || QUOTE_LINE.test(line.text)) break

    rows.push({
      cells: padCells(splitTableCells(line), columns, line),
      start: line.start,
      end: line.end,
    })
    end = line.end
    cursor += 1
  }

  return {
    block: { type: 'table', header, rows, start: headerLine.start, end },
    next: cursor,
  }
}

function padCells(
  cells: MarkdownTableCell[],
  columns: number,
  line: SourceLine,
): MarkdownTableCell[] {
  const padded = cells.slice(0, columns)

  while (padded.length < columns) {
    padded.push({ runs: [], start: line.end, end: line.end })
  }

  return padded
}

function splitTableCells(line: SourceLine): MarkdownTableCell[] {
  const text = line.text
  let start = 0
  let end = text.length

  while (start < end && /[ \t]/.test(text[start]!)) start += 1

  if (text[start] === '|') start += 1

  while (end > start && /[ \t]/.test(text[end - 1]!)) end -= 1

  if (end > start && text[end - 1] === '|') end -= 1

  const cells: MarkdownTableCell[] = []
  let cellStart = start
  let cursor = start

  while (cursor <= end) {
    if (cursor === end || (text[cursor] === '|' && text[cursor - 1] !== '\\')) {
      let from = cellStart
      let to = cursor

      while (from < to && /[ \t]/.test(text[from]!)) from += 1

      while (to > from && /[ \t]/.test(text[to - 1]!)) to -= 1

      cells.push({
        runs: parseInline(text.slice(from, to), line.start + from, EMPTY_STYLE),
        start: line.start + from,
        end: line.start + to,
      })
      cellStart = cursor + 1
    }

    cursor += 1
  }

  return cells
}

function parseParagraph(
  lines: SourceLine[],
  index: number,
): { block: MarkdownParagraphBlock; next: number } {
  const runs: MarkdownRun[] = []
  const start = lines[index]!.start
  let end = lines[index]!.end
  let cursor = index

  while (cursor < lines.length) {
    const line = lines[cursor]!

    if (cursor > index && startsBlock(lines, cursor)) break

    if (runs.length > 0) {
      runs.push({
        text: '',
        start: line.start - 1,
        end: line.start,
        style: EMPTY_STYLE,
        placeholder: true,
        kind: 'break',
      })
    }

    runs.push(...parseInline(line.text, line.start, EMPTY_STYLE))
    end = line.end
    cursor += 1
  }

  return {
    block: { type: 'paragraph', runs, start, end },
    next: cursor,
  }
}

function styleWith(style: MarkdownRunStyle, patch: Partial<MarkdownRunStyle>): MarkdownRunStyle {
  return { ...style, ...patch }
}

function textRun(
  text: string,
  start: number,
  style: MarkdownRunStyle,
  kind: MarkdownRun['kind'] = 'text',
): MarkdownRun {
  return {
    text,
    start,
    end: start + text.length,
    style,
    placeholder: false,
    kind,
  }
}

function parseInline(text: string, base: number, style: MarkdownRunStyle): MarkdownRun[] {
  const runs: MarkdownRun[] = []
  let buffer = ''
  let bufferStart = 0
  let index = 0

  function flush(): void {
    if (!buffer) return

    runs.push(textRun(buffer, bufferStart, style))
    buffer = ''
  }

  while (index < text.length) {
    const character = text[index]!

    if (character === '\\' && index + 1 < text.length && ESCAPABLE.test(text[index + 1]!)) {
      flush()
      runs.push(textRun(text[index + 1]!, base + index + 1, style))
      index += 2
      continue
    }

    if (character === '`') {
      const ticks = countMarker(text, index, '`')
      const close = text.indexOf('`'.repeat(ticks), index + ticks)

      if (close >= 0) {
        flush()

        let from = index + ticks
        let to = close

        if (
          to - from >= 2 &&
          text[from] === ' ' &&
          text[to - 1] === ' ' &&
          text.slice(from, to).trim()
        ) {
          from += 1
          to -= 1
        }

        runs.push({
          text: text.slice(from, to),
          start: base + from,
          end: base + to,
          style: styleWith(style, { code: true }),
          placeholder: false,
          kind: 'code',
        })
        index = close + ticks
        continue
      }
    }

    if (character === '!' && text[index + 1] === '[') {
      const link = parseLink(text, index + 1)

      if (link) {
        flush()
        runs.push({
          text: `图片：${link.label || '未命名'}`,
          start: base + index,
          end: base + link.end,
          style,
          placeholder: true,
          kind: 'image',
        })
        index = link.end
        continue
      }
    }

    if (character === '[') {
      const link = parseLink(text, index)

      if (link) {
        flush()
        runs.push(
          ...parseInline(link.label, base + link.labelStart, styleWith(style, { link: true })),
        )
        index = link.end
        continue
      }
    }

    if (character === '~' && text[index + 1] === '~') {
      const close = text.indexOf('~~', index + 2)

      if (close > index + 2) {
        flush()
        runs.push(
          ...parseInline(
            text.slice(index + 2, close),
            base + index + 2,
            styleWith(style, { strike: true }),
          ),
        )
        index = close + 2
        continue
      }
    }

    if (character === '*' || character === '_') {
      const marker = countMarker(text, index, character) >= 2 ? character.repeat(2) : character
      const opens = isEmphasisOpening(text, index, marker.length, character === '_')
      const close = opens
        ? findClosingMarker(text, index + marker.length, marker, character === '_')
        : -1

      if (close > index + marker.length) {
        flush()
        const patch = marker.length === 2 ? { bold: true } : { italic: true }
        runs.push(
          ...parseInline(
            text.slice(index + marker.length, close),
            base + index + marker.length,
            styleWith(style, patch),
          ),
        )
        index = close + marker.length
        continue
      }
    }

    if (character === '<' && /^<br\s*\/?>/i.test(text.slice(index))) {
      flush()
      const length = /^<br\s*\/?>/i.exec(text.slice(index))![0].length
      runs.push({
        text: '',
        start: base + index,
        end: base + index + length,
        style,
        placeholder: true,
        kind: 'break',
      })
      index += length
      continue
    }

    if (!buffer) bufferStart = base + index

    buffer += character
    index += 1
  }

  flush()

  return runs
}

function countMarker(text: string, index: number, marker: string): number {
  let count = 0

  while (text[index + count] === marker) count += 1

  return count
}

function findClosingMarker(
  text: string,
  from: number,
  marker: string,
  wordBoundary = false,
): number {
  let index = from

  while (index < text.length) {
    const found = text.indexOf(marker, index)

    if (found < 0) return -1

    // 单字符标记不能落在双字符标记内部。
    if (marker.length === 1 && (text[found + 1] === marker || text[found - 1] === marker)) {
      index = found + 1
      continue
    }

    if (wordBoundary) {
      const before = text[found - 1]
      const after = text[found + marker.length]

      // `_` 强调不能在单词内部闭合，避免 team_files_tree 被拆成斜体。
      if (before === undefined || /\s/.test(before)) {
        index = found + 1
        continue
      }

      if (after !== undefined && /[\p{L}\p{N}]/u.test(after)) {
        index = found + 1
        continue
      }
    }

    return found
  }

  return -1
}

function isEmphasisOpening(
  text: string,
  index: number,
  markerLength: number,
  wordBoundary: boolean,
): boolean {
  const after = text[index + markerLength]

  if (after === undefined || /\s/.test(after)) return false

  if (!wordBoundary) return true

  const before = text[index - 1]

  return before === undefined || !/[\p{L}\p{N}]/u.test(before)
}

function parseLink(
  text: string,
  openIndex: number,
): { label: string; labelStart: number; end: number } | null {
  if (text[openIndex] !== '[') return null

  let depth = 0
  let index = openIndex

  for (; index < text.length; index += 1) {
    const character = text[index]

    if (character === '\\') {
      index += 1
      continue
    }

    if (character === '[') depth += 1
    else if (character === ']') {
      depth -= 1
      if (depth === 0) break
    }
  }

  if (index >= text.length || text[index] !== ']') return null

  const closeBracket = index

  if (text[closeBracket + 1] !== '(') return null

  let parenDepth = 0
  let cursor = closeBracket + 1

  for (; cursor < text.length; cursor += 1) {
    const character = text[cursor]

    if (character === '\\') {
      cursor += 1
      continue
    }

    if (character === '(') parenDepth += 1
    else if (character === ')') {
      parenDepth -= 1
      if (parenDepth === 0) break
    }
  }

  if (cursor >= text.length || text[cursor] !== ')') return null

  return {
    label: text.slice(openIndex + 1, closeBracket),
    labelStart: openIndex + 1,
    end: cursor + 1,
  }
}
