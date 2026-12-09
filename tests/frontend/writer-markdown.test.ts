import { describe, expect, it } from 'vitest'

import {
  detectJsonWarnings,
  detectMarkdownWarnings,
  parseMarkdownToDocument,
  serializeDocumentToMarkdown,
} from '@/features/writer/services/editor/markdownConversion'

describe('writer markdown conversion', () => {
  it('parses supported markdown into a TipTap document', () => {
    const parsed = parseMarkdownToDocument(
      '# 标题\n\n**粗体** 与 *斜体*\n\n- 第一项\n- 第二项\n\n> 引用\n\n```js\nconst a = 1\n```\n\n---',
    )

    expect(parsed.contentJson.type).toBe('doc')
    expect(parsed.warnings).toEqual([])

    const serialized = serializeDocumentToMarkdown(parsed.contentJson)
    expect(serialized.markdown).toContain('# 标题')
    expect(serialized.markdown).toContain('**粗体**')
    expect(serialized.markdown).toContain('- 第一项')
    expect(serialized.markdown).toContain('> 引用')
  })

  it('warns about unsupported markdown constructs', () => {
    const warnings = detectMarkdownWarnings(
      '- [ ] 任务\n\n[^1]: 脚注\n\n<div>html</div>\n\n![图](https://example.com/a.png)',
    )

    expect(warnings.join('\n')).toContain('任务列表')
    expect(warnings.join('\n')).toContain('脚注')
    expect(warnings.join('\n')).toContain('HTML')
    expect(warnings.join('\n')).toContain('远程图片')
  })

  it('parses and serializes basic markdown tables', () => {
    const parsed = parseMarkdownToDocument(
      '| 姓名 | 年龄 |\n| --- | --- |\n| 甲 | 20 |\n| 乙 | 30 |',
    )

    const table = (parsed.contentJson.content as Array<Record<string, unknown>>).find(
      (node) => node.type === 'table',
    )
    expect(table).toBeTruthy()
    expect(parsed.warnings).toEqual([])

    const serialized = serializeDocumentToMarkdown(parsed.contentJson)
    expect(serialized.warnings).toEqual([])
    expect(serialized.markdown).toContain('姓名')
    expect(serialized.markdown).toContain('|')
    expect(serialized.markdown).toContain('甲')
  })

  it('warns when document JSON contains unsupported nodes or remote images', () => {
    const warnings = detectJsonWarnings({
      type: 'doc',
      content: [
        {
          type: 'table',
          content: [],
        },
        {
          type: 'image',
          attrs: { src: 'https://example.com/a.png' },
        },
        {
          type: 'text',
          text: '高亮',
          marks: [{ type: 'highlight' }],
        },
      ],
    })

    expect(warnings.join('\n')).not.toContain('table')
    expect(warnings.join('\n')).toContain('非资料库图片')
    expect(warnings.join('\n')).toContain('highlight')
  })
})
