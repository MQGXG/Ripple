import { describe, expect, it } from 'vitest'
import {
  markdownHeadingTitle,
  parseMarkdownBlocks,
  parseMarkdownHeading,
} from '@/features/reader/services/markdownReader'
import type { MarkdownBlock, MarkdownRun } from '@/features/reader/services/markdownReader'
import { renderMarkdownBlocks } from '@/features/reader/services/markdownSegments'
import { splitMarkdownChapters } from '@/features/reader/services/chapterRules'

function blockRuns(block: MarkdownBlock): MarkdownRun[] {
  return block.type === 'heading' || block.type === 'paragraph' || block.type === 'code'
    ? block.runs
    : []
}

describe('parseMarkdownBlocks', () => {
  it('parses headings and keeps original source offsets', () => {
    const source = '# 标题\n\n正文 **加粗** 结束\n'
    const blocks = parseMarkdownBlocks(source)

    expect(blocks[0]).toMatchObject({ type: 'heading', level: 1, start: 0 })
    expect(blockRuns(blocks[0]!)[0]).toMatchObject({
      text: '标题',
      start: 2,
      end: 4,
    })
  })

  it('parses inline styles without breaking word-internal underscores', () => {
    const source = '**粗体** *斜体* ~~删除~~ `代码` [链接](https://example.com)'
    const block = parseMarkdownBlocks(source)[0]!
    const runs = blockRuns(block)

    expect(runs.find((run) => run.text === '粗体')?.style.bold).toBe(true)
    expect(runs.find((run) => run.text === '斜体')?.style.italic).toBe(true)
    expect(runs.find((run) => run.text === '删除')?.style.strike).toBe(true)
    expect(runs.find((run) => run.text === '代码')).toMatchObject({ kind: 'code' })
    expect(runs.find((run) => run.text === '链接')?.style.link).toBe(true)

    const underscored = parseMarkdownBlocks('字段 team_files_tree 保持不变。')[0]!
    const underscoredRuns = blockRuns(underscored)

    expect(underscoredRuns.every((run) => !run.style.italic && !run.style.bold)).toBe(true)
    expect(underscoredRuns.map((run) => run.text).join('')).toBe('字段 team_files_tree 保持不变。')
  })

  it('renders images as placeholders instead of loading external resources', () => {
    const block = parseMarkdownBlocks('看图 ![截图](https://example.com/a.png) 结束')[0]!
    const runs = blockRuns(block)
    const image = runs.find((run) => run.kind === 'image')

    expect(image).toMatchObject({ text: '图片：截图', placeholder: true })
  })

  it('parses GFM tables with aligned cells', () => {
    const source = '| 名称 | 值 |\n|---|---|\n| a | `b` |\n'
    const table = parseMarkdownBlocks(source)[0]!

    expect(table.type).toBe('table')

    if (table.type !== 'table') return

    expect(table.header?.cells).toHaveLength(2)
    expect(table.header?.cells[0]?.runs[0]?.text).toBe('名称')
    expect(table.rows).toHaveLength(1)
    expect(table.rows[0]?.cells[1]?.runs[0]).toMatchObject({ text: 'b', kind: 'code' })
    expect(table.rows[0]?.cells[1]?.runs[0]?.start).toBe(source.indexOf('`b`') + 1)
  })

  it('parses nested lists and keeps item offsets', () => {
    const source = '- 第一项\n- 第二项\n  - 嵌套项\n'
    const list = parseMarkdownBlocks(source)[0]!

    expect(list.type).toBe('list')

    if (list.type !== 'list') return

    expect(list.items).toHaveLength(2)
    expect(list.items[0]?.runs[0]?.text).toBe('第一项')
    expect(list.items[1]?.children[0]?.type).toBe('list')
    expect(list.items[0]?.start).toBe(0)
  })

  it('keeps fenced code verbatim and ignores markdown inside it', () => {
    const source = '```ts\nconst a = 1;\nlink [x](y)\n```\n'
    const block = parseMarkdownBlocks(source)[0]!

    expect(block.type).toBe('code')

    if (block.type !== 'code') return

    expect(block.language).toBe('ts')
    expect(block.runs[0]?.text).toBe('const a = 1;\nlink [x](y)')
    expect(source.slice(block.runs[0]!.start, block.runs[0]!.end)).toBe(block.runs[0]!.text)
  })

  it('parses block quotes recursively', () => {
    const block = parseMarkdownBlocks('> 引用 **粗体**\n> 第二行\n')[0]!

    expect(block.type).toBe('quote')

    if (block.type !== 'quote') return

    expect(block.blocks[0]?.type).toBe('paragraph')
  })
})

describe('renderMarkdownBlocks', () => {
  it('splits highlights and search ranges by original offsets', () => {
    const source = '正文 **加粗** 结束'
    const blocks = parseMarkdownBlocks(source)
    const boldStart = source.indexOf('加粗')
    const highlighted = renderMarkdownBlocks(
      blocks,
      [{ start: boldStart, end: boldStart + 1, color: 'yellow' }],
      null,
    )[0]!
    const searched = renderMarkdownBlocks(blocks, [], {
      start: 0,
      end: boldStart + 2,
    })[0]!

    expect(highlighted.type).toBe('paragraph')

    if (highlighted.type !== 'paragraph') return

    expect(
      highlighted.segments
        .filter((segment) => segment.color === 'yellow')
        .map((segment) => segment.text)
        .join(''),
    ).toBe('加')

    expect(searched.type).toBe('paragraph')

    if (searched.type !== 'paragraph') return

    // Markdown 标记 `**` 不在可见文本里，搜索跨过它时仍按原文偏移切分。
    expect(
      searched.segments
        .filter((segment) => segment.search)
        .map((segment) => segment.text)
        .join(''),
    ).toBe('正文 加粗')
  })
})

describe('markdown chapter splitting', () => {
  it('uses the repeated shallowest heading level and keeps the preface', () => {
    const source = [
      '# 书名',
      '',
      '> 说明',
      '',
      '## 第一节',
      '内容一',
      '',
      '### 小节',
      '细节',
      '',
      '## 第二节',
      '内容二',
      '',
    ].join('\n')
    const chapters = splitMarkdownChapters(source)

    expect(chapters.map((chapter) => chapter.title)).toEqual(['前言', '第一节', '第二节'])
    expect(chapters[0]?.content).toBe('> 说明')
    expect(chapters[1]?.content).toContain('### 小节')
    expect(chapters[2]?.content).toBe('内容二')
  })

  it('falls back when the document has no headings', () => {
    expect(splitMarkdownChapters('只有正文。\n第二行。')).toEqual([])
  })

  it('recognizes atx headings only with a space', () => {
    expect(parseMarkdownHeading('# 标题')).toEqual({ level: 1, title: '标题' })
    expect(parseMarkdownHeading('#标题')).toBeNull()
    expect(markdownHeadingTitle('### 三级')).toBeNull()
  })
})
