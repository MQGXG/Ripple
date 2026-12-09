import { describe, expect, it } from 'vitest'

import { createSensitiveMatcher } from '@/features/writer/services/sensitiveMatcher'

describe('createSensitiveMatcher', () => {
  it('finds all occurrences, including overlapping long and short words', () => {
    const matcher = createSensitiveMatcher([
      { word: '赌博', label: '赌博违禁' },
      { word: '网络赌博', label: '赌博违禁' },
    ])

    const matches = matcher.find('网络赌博和赌博都违法')

    expect(matches).toHaveLength(2)
    expect(matches.map((item) => item.word)).toEqual(['网络赌博', '赌博'])
    expect(matches[0]).toMatchObject({ from: 0, to: 4, label: '赌博违禁' })
    expect(matches[1]).toMatchObject({ from: 5, to: 7 })
  })

  it('matches Latin words case-insensitively and keeps label metadata', () => {
    const matcher = createSensitiveMatcher([{ word: 'AV女优', label: '色情低俗' }])

    const matches = matcher.find('这是 av女优 的内容')

    expect(matches).toHaveLength(1)
    expect(matches[0]).toMatchObject({ word: 'AV女优', label: '色情低俗', from: 3, to: 7 })
  })

  it('ignores single-character and empty entries', () => {
    const matcher = createSensitiveMatcher([
      { word: '杀', label: '暴力血腥' },
      { word: '   ', label: '其他' },
      { word: '毒品', label: '违法犯罪' },
    ])

    expect(matcher.size).toBe(1)
    expect(matcher.find('杀 毒')).toEqual([])
    expect(matcher.find('毒品')).toHaveLength(1)
  })
})
