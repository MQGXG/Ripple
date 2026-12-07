import { describe, expect, it } from 'vitest'

import { hsvToHex, rgbToHsv } from '@/theme/colorMath'
import {
  defaultWriterCaretColor,
  defaultWriterRuleColor,
  normalizeWriterColor,
  writerCaretPalette,
  writerRgba,
  writerRulePalette,
} from '@/theme/writerColors'

describe('writer color helpers', () => {
  it('round-trips between hex and hsv', () => {
    for (const color of [...writerRulePalette, '#000000', '#ffffff', '#ff0000']) {
      const { h, s, v } = rgbToHsv(color)
      expect(hsvToHex(h, s, v)).toBe(color)
    }
  })

  it('clamps hsv values into the valid range', () => {
    expect(hsvToHex(-120, 2, 2)).toBe('#0000ff')
    expect(hsvToHex(360, 1, 1)).toBe('#ff0000')
    expect(hsvToHex(480, 0, 1)).toBe('#ffffff')
    expect(hsvToHex(0, 0, 0)).toBe('#000000')
  })

  it('normalizes custom hex colors with a fallback', () => {
    expect(normalizeWriterColor('#AABBCC', '#000000')).toBe('#aabbcc')
    expect(normalizeWriterColor('red', defaultWriterRuleColor)).toBe(defaultWriterRuleColor)
    expect(normalizeWriterColor(null, defaultWriterCaretColor)).toBe(defaultWriterCaretColor)
  })

  it('converts hex plus alpha into rgba', () => {
    expect(writerRgba('#112233', 0.5)).toBe('rgba(17, 34, 51, 0.5)')
    expect(writerRgba('#112233', 2)).toBe('rgba(17, 34, 51, 1)')
    expect(writerRgba('#112233', -1)).toBe('rgba(17, 34, 51, 0)')
  })

  it('keeps the custom palettes non-empty and unique', () => {
    expect(new Set(writerRulePalette).size).toBe(writerRulePalette.length)
    expect(new Set(writerCaretPalette).size).toBe(writerCaretPalette.length)
    expect(writerRulePalette).toContain(defaultWriterRuleColor)
    expect(writerCaretPalette).toContain(defaultWriterCaretColor)
  })
})
