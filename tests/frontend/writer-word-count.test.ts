import { describe, expect, it } from 'vitest'

import { countWords } from '@/features/writer/services/wordCount'

describe('countWords', () => {
  it('counts CJK characters one by one', () => {
    expect(countWords('你好，世界！')).toBe(4)
  })

  it('counts mixed CJK and Latin words', () => {
    expect(countWords('观澜 Ripple 写作')).toBe(5)
  })

  it('treats continuous letters and digits as one word', () => {
    expect(countWords('hello-world 2026')).toBe(3)
  })

  it('ignores whitespace and punctuation', () => {
    expect(countWords('   ')).toBe(0)
    expect(countWords('……，。！')).toBe(0)
  })

  it('counts Japanese and Korean characters', () => {
    expect(countWords('こんにちは 세계')).toBe(7)
  })

  it('handles empty and line-broken text', () => {
    expect(countWords('')).toBe(0)
    expect(countWords('第一段\n第二段')).toBe(6)
  })
})
