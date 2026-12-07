import { describe, expect, it } from 'vitest'

import { countWords } from '@/features/writer/services/wordCount'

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
