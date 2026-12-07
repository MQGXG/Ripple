import { describe, expect, it } from 'vitest'

import { plainTextToDocument } from '@/features/writer/services/plainText'

describe('plainTextToDocument', () => {
  it('splits non-empty lines into paragraphs', () => {
    const document = plainTextToDocument('第一段\n\n第二段\r\n  第三段  \n')

    expect(document).toEqual({
      type: 'doc',
      content: [
        {
          type: 'paragraph',
          content: [{ type: 'text', text: '第一段' }],
        },
        {
          type: 'paragraph',
          content: [{ type: 'text', text: '第二段' }],
        },
        {
          type: 'paragraph',
          content: [{ type: 'text', text: '第三段' }],
        },
      ],
    })
  })

  it('returns an empty doc for blank text', () => {
    expect(plainTextToDocument(' \n\n ')).toEqual({ type: 'doc', content: [] })
  })
})
