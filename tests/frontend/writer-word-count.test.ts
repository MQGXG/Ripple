import { describe, expect, it } from 'vitest'

import {
  countWords,
  documentTextFromJson,
} from '@/features/writer/services/wordCount'

describe('countWords', () => {
  it('counts CJK characters one by one', () => {
    expect(countWords('你好，世界！')).toBe(6)
  })

  it('counts mixed CJK and Latin characters', () => {
    expect(countWords('观澜 Ripple 写作')).toBe(10)
  })

  it('counts letters, digits and punctuation per character', () => {
    expect(countWords('hello-world 2026')).toBe(15)
  })

  it('ignores whitespace but counts punctuation', () => {
    expect(countWords('   ')).toBe(0)
    expect(countWords('……，。！')).toBe(5)
  })

  it('counts Japanese and Korean characters', () => {
    expect(countWords('こんにちは 세계')).toBe(7)
  })

  it('handles empty and line-broken text', () => {
    expect(countWords('')).toBe(0)
    expect(countWords('第一段\n第二段')).toBe(6)
  })
})

describe('documentTextFromJson', () => {
  it('extracts text from blocks and hard breaks', () => {
    const text = documentTextFromJson({
      type: 'doc',
      content: [
        { type: 'paragraph', content: [{ type: 'text', text: '第一段' }] },
        { type: 'paragraph', content: [{ type: 'text', text: '第二段' }] },
        {
          type: 'paragraph',
          content: [
            { type: 'text', text: '第一行' },
            { type: 'hardBreak' },
            { type: 'text', text: '第二行' },
          ],
        },
      ],
    })

    expect(text).toBe('第一段\n第二段\n第一行\n第二行')
    expect(countWords(text)).toBe(12)
  })

  it('counts image alt text like the backend', () => {
    const text = documentTextFromJson({
      type: 'doc',
      content: [
        { type: 'paragraph', content: [{ type: 'text', text: '插图' }] },
        { type: 'image', attrs: { src: 'attachments/a.png', alt: '配图说明' } },
      ],
    })

    expect(text).toBe('插图\n配图说明')
    expect(countWords(text)).toBe(6)
  })

  it('ignores empty and malformed nodes', () => {
    expect(documentTextFromJson(null)).toBe('')
    expect(documentTextFromJson({ type: 'doc', content: [null, 42] })).toBe('')
  })
})
