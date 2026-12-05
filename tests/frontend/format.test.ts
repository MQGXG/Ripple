import { describe, expect, it } from 'vitest'
import { formatBytes, formatPercent } from '@/utils/format'

describe('format helpers', () => {
  it('formats bytes with sensible units', () => {
    expect(formatBytes(512)).toBe('512 B')
    expect(formatBytes(2048)).toBe('2.0 KB')
    expect(formatBytes(3 * 1024 * 1024)).toBe('3.0 MB')
  })

  it('keeps one decimal for very small percentages', () => {
    expect(formatPercent(0)).toBe('0%')
    expect(formatPercent(0.0042)).toBe('0.4%')
    expect(formatPercent(0.42)).toBe('42%')
    expect(formatPercent(1)).toBe('100%')
  })
})
