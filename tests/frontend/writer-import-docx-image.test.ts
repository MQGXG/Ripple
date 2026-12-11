import { describe, expect, it } from 'vitest'

import { parseMarkdownToDocument } from '@/features/writer/services/editor/markdownConversion'

describe('DOCX 图片占位符', () => {
  it('Markdown 图片占位符会转换为 image 节点', () => {
    const result = parseMarkdownToDocument(
      '![示意图](attachments/__docx_import__/rId5.png)',
    )
    const serialized = JSON.stringify(result.contentJson)

    expect(serialized).toContain('"type":"image"')
    expect(serialized).toContain('attachments/__docx_import__/rId5.png')
    expect(serialized).toContain('示意图')
  })
})
