import { ref } from 'vue'
import { getSetting, setSetting, SettingsKeys } from '@/services/settings'
import { parseMarkdownHeading } from './markdownReader'
import { splitTextChaptersBy, type ChapterTitleMatcher, type TextChapter } from './textReader'

export interface ChapterMatchRule {
  id: string
  name: string
  pattern: string
  enabled: boolean
  builtIn: boolean
  examples: string[]
}

export const defaultChapterRules: ChapterMatchRule[] = [
  {
    id: 'builtin-cn',
    name: '中文章节',
    pattern: '^\\s*(第[0-9零一二三四五六七八九十百千万两]{1,12}[章节卷回部篇]\\s*.{0,60})\\s*$',
    enabled: true,
    builtIn: true,
    examples: ['第1章 开始', '第十二回 风起', '第三卷 山河'],
  },
  {
    id: 'builtin-alt',
    name: '序章 / 番外',
    pattern: '^\\s*((?:序章|楔子|引子|前言|序言|尾声|后记|番外)[^\\n]{0,40})\\s*$',
    enabled: true,
    builtIn: true,
    examples: ['序章', '楔子 雨夜', '番外 后来'],
  },
  {
    id: 'builtin-en',
    name: 'Chapter N',
    pattern: '^\\s*((?:Chapter|CHAPTER|chapter)\\s+[0-9IVXLCDMivxlcdm]{1,8}\\b.{0,60})\\s*$',
    enabled: true,
    builtIn: true,
    examples: ['Chapter 1', 'CHAPTER XII - The End'],
  },
  {
    id: 'builtin-num',
    name: '数字序号',
    pattern: '^\\s*([0-9]{1,4}[、.．]\\s*.{0,60})\\s*$',
    enabled: false,
    builtIn: true,
    examples: ['1、开始', '001. 归途'],
  },
]

const STORAGE_KEY = SettingsKeys.readerChapterRules

function cloneRule(rule: ChapterMatchRule): ChapterMatchRule {
  return { ...rule, examples: [...rule.examples] }
}

export function cloneChapterRules(rules: ChapterMatchRule[]): ChapterMatchRule[] {
  return rules.map(cloneRule)
}

function isRule(value: unknown): value is ChapterMatchRule {
  if (!value || typeof value !== 'object') return false
  const rule = value as Record<string, unknown>
  return (
    typeof rule.id === 'string' &&
    typeof rule.name === 'string' &&
    typeof rule.pattern === 'string' &&
    typeof rule.enabled === 'boolean' &&
    typeof rule.builtIn === 'boolean' &&
    Array.isArray(rule.examples)
  )
}

export function normalizeChapterRules(raw: unknown): ChapterMatchRule[] {
  if (!Array.isArray(raw)) return cloneChapterRules(defaultChapterRules)

  const rules = raw
    .filter(isRule)
    .map((rule) => ({
      id: rule.id.trim(),
      name: rule.name.trim() || '未命名规则',
      pattern: rule.pattern.trim(),
      enabled: rule.enabled,
      builtIn: rule.builtIn,
      examples: rule.examples.filter((example): example is string => typeof example === 'string'),
    }))
    .filter((rule) => rule.id && rule.pattern)

  return rules.length > 0 ? rules : cloneChapterRules(defaultChapterRules)
}

interface CompiledRule {
  regex: RegExp
}

export function compileChapterRules(rules: ChapterMatchRule[]): CompiledRule[] {
  const compiled: CompiledRule[] = []

  for (const rule of rules) {
    if (!rule.enabled || !rule.pattern.trim()) continue

    try {
      compiled.push({ regex: new RegExp(rule.pattern) })
    } catch {
      // 非法正则跳过，编辑页会单独提示。
    }
  }

  return compiled
}

export function matchChapterTitle(line: string, compiled: CompiledRule[]): string | null {
  const text = line.replace(/\r?\n$/, '')

  for (const rule of compiled) {
    const match = text.match(rule.regex)

    if (!match) continue

    const first = (match[1] ?? '').trim()
    const second = (match[2] ?? '').trim()
    const title = (first && second ? `${first} ${second}` : first || match[0]).trim()

    if (title) return title.slice(0, 120)
  }

  return null
}

export function splitTextChaptersWithRules(text: string, rules: ChapterMatchRule[]): TextChapter[] {
  const compiled = compileChapterRules(rules)
  const matcher: ChapterTitleMatcher = (line) => matchChapterTitle(line, compiled)
  return splitTextChaptersBy(text, matcher)
}

/**
 * Markdown 章节拆分：
 * 1. 统计各层级标题数量，取「出现次数 ≥ 2 的最浅层级」作为章节层级；
 * 2. 文档开头单独的一个一级标题视为书名，不进入正文；
 * 3. 章节层级标题之前的内容作为「前言」保留。
 * 没有标题时返回空数组，交给 TXT 章节规则兜底。
 */
export function splitMarkdownChapters(text: string): TextChapter[] {
  const lines = text.replace(/\r\n?/g, '\n').split('\n')
  const headings: Array<{ level: number; title: string; index: number }> = []

  lines.forEach((line, index) => {
    const heading = parseMarkdownHeading(line)

    if (heading) headings.push({ ...heading, index })
  })

  if (headings.length === 0) return []

  const counts = new Map<number, number>()

  for (const heading of headings) {
    counts.set(heading.level, (counts.get(heading.level) ?? 0) + 1)
  }

  const repeated = [...counts.entries()]
    .filter(([, count]) => count >= 2)
    .sort((a, b) => a[0] - b[0])
  const level = repeated[0]?.[0] ?? Math.min(...headings.map((heading) => heading.level))
  const chapterHeadings = headings.filter((heading) => heading.level === level)
  const chapters: TextChapter[] = []
  const firstIndex = chapterHeadings[0]!.index
  let contentStart = 0

  if (level > 1 && counts.get(1) === 1) {
    const bookTitle = headings.find((heading) => heading.level === 1)

    if (bookTitle && bookTitle.index <= 1) {
      contentStart = bookTitle.index + 1

      while (contentStart < lines.length && lines[contentStart]!.trim() === '') {
        contentStart += 1
      }
    }
  }

  const preface = lines.slice(contentStart, firstIndex).join('\n').trim()

  if (preface) chapters.push({ title: '前言', content: preface })

  for (let index = 0; index < chapterHeadings.length; index += 1) {
    const current = chapterHeadings[index]!
    const next = chapterHeadings[index + 1]
    const content = lines
      .slice(current.index + 1, next ? next.index : lines.length)
      .join('\n')
      .trim()

    chapters.push({ title: current.title, content })
  }

  return chapters
}

/**
 * 按格式选择拆章方式：Markdown 优先标题，TXT 使用用户章节规则。
 * 章节规则面板仍只对 TXT 生效，Markdown 的标题层级才是结构来源。
 */
export function splitChaptersForFormat(
  text: string,
  rules: ChapterMatchRule[],
  format: 'txt' | 'md',
): TextChapter[] {
  if (format === 'md') {
    const chapters = splitMarkdownChapters(text)

    if (chapters.length > 0) return chapters
  }

  return splitTextChaptersWithRules(text, rules)
}

export function previewChapterRule(
  pattern: string,
  examples: string[],
):
  | { kind: 'empty' }
  | { kind: 'error'; message: string }
  | { kind: 'items'; items: Array<{ text: string; hit: boolean; title: string }> } {
  const lines = examples.map((line) => line.trim()).filter(Boolean)

  if (lines.length === 0) return { kind: 'empty' }

  let regex: RegExp

  try {
    regex = new RegExp(pattern)
  } catch {
    return { kind: 'error', message: '正则表达式无效' }
  }

  const items = lines.map((line) => {
    const match = line.match(regex)
    const first = (match?.[1] ?? '').trim()
    const second = (match?.[2] ?? '').trim()
    const title = match ? (first && second ? `${first} ${second}` : first || match[0]).trim() : ''

    return { text: title || line, hit: Boolean(match), title }
  })

  return { kind: 'items', items }
}

export function loadChapterRules(): ChapterMatchRule[] {
  try {
    const raw = getSetting(STORAGE_KEY)
    return raw ? normalizeChapterRules(JSON.parse(raw)) : cloneChapterRules(defaultChapterRules)
  } catch {
    return cloneChapterRules(defaultChapterRules)
  }
}

export function saveChapterRules(rules: ChapterMatchRule[]): void {
  try {
    setSetting(STORAGE_KEY, JSON.stringify(rules))
  } catch {
    // 章节规则写入失败不阻断阅读。
  }
}

const chapterRules = ref<ChapterMatchRule[]>(loadChapterRules())

export function useReaderChapterRules() {
  function updateRules(rules: ChapterMatchRule[]): void {
    chapterRules.value = normalizeChapterRules(rules)
    saveChapterRules(chapterRules.value)
  }

  function resetRules(): void {
    chapterRules.value = cloneChapterRules(defaultChapterRules)
    saveChapterRules(chapterRules.value)
  }

  return { chapterRules, updateRules, resetRules }
}
