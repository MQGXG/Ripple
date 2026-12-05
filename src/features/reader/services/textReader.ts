import { clampPercentage } from './readerUtils'

export interface TextChapter {
  title: string
  content: string
}

const MAX_HEADING_LENGTH = 80
const CHINESE_NUMERALS = '零一二三四五六七八九十百千万两'
const CHINESE_UNITS = '章节卷回部篇'

/**
 * 与后端 txt 解析保持一致的标题识别规则：
 * `第1章`、`第十二卷`、`Chapter 3`，且必须是短行。
 */
export function isTextHeading(line: string): boolean {
  const trimmed = line.trim()

  if (!trimmed || Array.from(trimmed).length > MAX_HEADING_LENGTH) {
    return false
  }

  if (trimmed.startsWith('第')) {
    const rest = trimmed.slice(1)
    let digits = 0

    for (const character of rest) {
      if (/[0-9]/.test(character) || CHINESE_NUMERALS.includes(character)) {
        digits += 1
      } else {
        break
      }
    }

    if (digits > 0) {
      const next = Array.from(rest)[digits]

      if (next && CHINESE_UNITS.includes(next)) {
        return true
      }
    }
  }

  const lower = trimmed.toLowerCase()

  if (lower.startsWith('chapter')) {
    const rest = lower.slice('chapter'.length).trimStart()

    if (rest && /[0-9]/.test(rest[0])) {
      return true
    }
  }

  return false
}

export type ChapterTitleMatcher = (line: string) => string | null

/**
 * 用给定匹配器拆分章节。匹配器返回标题表示命中，返回 null 表示正文。
 * 存在标题时丢弃第一个标题之前的内容（通常是书名、作者、简介）。
 */
export function splitTextChaptersBy(text: string, matchTitle: ChapterTitleMatcher): TextChapter[] {
  const lines = text.replace(/\r\n?/g, '\n').split('\n')
  const firstHeading = lines.findIndex((line) => matchTitle(line) !== null)
  const start = firstHeading >= 0 ? firstHeading : 0
  const chapters: Array<{ title: string; lines: string[] }> = []
  let current: { title: string; lines: string[] } | null = null

  for (let index = start; index < lines.length; index += 1) {
    const line = lines[index]
    const title = matchTitle(line)

    if (title) {
      if (current) {
        chapters.push(current)
      }

      current = { title, lines: [] }
    } else {
      if (!current) {
        current = { title: '全文', lines: [] }
      }

      current.lines.push(line)
    }
  }

  if (current) {
    chapters.push(current)
  }

  if (chapters.length === 0) {
    chapters.push({ title: '全文', lines: [] })
  }

  return chapters.map((chapter) => ({
    title: chapter.title,
    content: chapter.lines.join('\n').trim(),
  }))
}

/**
 * 默认章节拆分：`第N章`、`第十二卷`、`Chapter N`，且必须是短行。
 */
export function splitTextChapters(text: string): TextChapter[] {
  return splitTextChaptersBy(text, (line) => (isTextHeading(line) ? line.trim() : null))
}

export interface TextParagraphRange {
  text: string
  start: number
  end: number
}

/**
 * 把章节内容拆成段，并保留原文中的字符偏移。
 * 优先按空行分段；没有空行时退回按单行分段，避免整章只有一个巨大段落。
 */
export function splitTextParagraphsWithRanges(text: string): TextParagraphRange[] {
  const normalized = text.replace(/\r\n?/g, '\n')

  if (!normalized.trim()) return []

  const parts = normalized.split(/(\n[ \t]*\n+)/)
  const blocks: TextParagraphRange[] = []
  let cursor = 0
  let hasBlankSeparator = false

  for (const part of parts) {
    if (/^\n[ \t]*\n+$/.test(part)) {
      hasBlankSeparator = true
      cursor += part.length
      continue
    }

    const leading = part.length - part.trimStart().length
    const trailing = part.length - part.trimEnd().length
    const value = part.trim()

    if (value) {
      blocks.push({
        text: value,
        start: cursor + leading,
        end: cursor + part.length - trailing,
      })
    }

    cursor += part.length
  }

  if (blocks.length > 1 || hasBlankSeparator) return blocks

  const lines: TextParagraphRange[] = []
  let lineStart = 0

  for (const line of normalized.split('\n')) {
    const leading = line.length - line.trimStart().length
    const trailing = line.length - line.trimEnd().length
    const value = line.trim()

    if (value) {
      lines.push({
        text: value,
        start: lineStart + leading,
        end: lineStart + line.length - trailing,
      })
    }

    lineStart += line.length + 1
  }

  return lines
}

export function splitTextParagraphs(text: string): string[] {
  return splitTextParagraphsWithRanges(text).map((paragraph) => paragraph.text)
}

/**
 * 文本阅读进度：章节序号 + 当前章节内的滚动比例。
 */
export function textProgress(
  chapterIndex: number,
  chapterCount: number,
  scrollTop: number,
  scrollHeight: number,
  clientHeight: number,
): number {
  if (chapterCount <= 0) return 0

  const ratio = clampPercentage(scrollTop / Math.max(1, scrollHeight - clientHeight))
  return clampPercentage((chapterIndex + ratio) / chapterCount)
}
