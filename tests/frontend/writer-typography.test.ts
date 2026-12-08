import { beforeEach, describe, expect, it, vi } from 'vitest'

const { getSetting, setSetting } = vi.hoisted(() => ({
  getSetting: vi.fn<() => string | null>(() => null),
  setSetting: vi.fn(),
}))

vi.mock('@/services/settings', () => ({
  getSetting,
  setSetting,
  SettingsKeys: { writerTypography: 'ui.writer.typography' },
}))

import {
  DEFAULT_WRITER_TYPOGRAPHY,
  importedFontFamily,
  normalizeWriterTypography,
  useWriterTypography,
  writerFontStack,
} from '@/features/writer/composables/useWriterTypography'

describe('normalizeWriterTypography', () => {
  it('returns defaults for invalid input', () => {
    expect(normalizeWriterTypography(null)).toEqual(DEFAULT_WRITER_TYPOGRAPHY)
    expect(normalizeWriterTypography('bad')).toEqual(DEFAULT_WRITER_TYPOGRAPHY)
    expect(normalizeWriterTypography({})).toEqual(DEFAULT_WRITER_TYPOGRAPHY)
  })

  it('clamps out-of-range numbers', () => {
    expect(
      normalizeWriterTypography({
        fontSize: 2,
        lineHeight: 9,
        contentWidth: 10,
        paragraphSpacing: -4,
        letterSpacing: 4,
        ruleOpacity: 0,
        firstLineIndent: false,
      }),
    ).toMatchObject({
      fontSize: 14,
      lineHeight: 2.4,
      contentWidth: 520,
      paragraphSpacing: 0,
      letterSpacing: 0.3,
      ruleOpacity: 0.1,
    })

    expect(normalizeWriterTypography({ contentWidth: 5000 }).contentWidth).toBe(4000)
  })

  it('keeps valid values and rejects invalid enum / boolean values', () => {
    const normalized = normalizeWriterTypography({
      fontFamily: 'serif',
      fontSize: 22,
      lineHeight: 1.8,
      contentWidth: 840,
      paragraphSpacing: 1.25,
      firstLineIndent: 'yes',
      ruledLines: 'yes',
      ruleStyle: 'wave',
      ruleTone: 'rainbow',
      caretTone: 'neon',
    })

    expect(normalized).toMatchObject({
      fontFamily: 'serif',
      fontSize: 22,
      lineHeight: 1.8,
      contentWidth: 840,
      paragraphSpacing: 1,
      firstLineIndent: true,
      ruledLines: true,
      ruleStyle: 'short-dash',
      ruleThickness: 1,
      ruleTone: 'border',
      caretTone: 'accent',
    })
  })

  it('maps the legacy dashed rule to the short dash style', () => {
    expect(normalizeWriterTypography({ ruleStyle: 'dashed' }).ruleStyle).toBe('short-dash')
    expect(normalizeWriterTypography({ ruleStyle: 'long-dash' }).ruleStyle).toBe('long-dash')
    expect(normalizeWriterTypography({ ruleStyle: 'double' }).ruleStyle).toBe('double')
  })

  it('falls back to sans for unknown font families', () => {
    expect(normalizeWriterTypography({ fontFamily: 'mono' }).fontFamily).toBe('sans')
    expect(normalizeWriterTypography({ fontFamily: 'imported:../evil' }).fontFamily).toBe('sans')
    expect(normalizeWriterTypography({ fontFamily: 'imported:abc-123' }).fontFamily).toBe(
      'imported:abc-123',
    )
  })

  it('builds safe font stacks for built-in and imported fonts', () => {
    expect(writerFontStack('serif')).toContain('Songti SC')
    expect(writerFontStack('missing')).toContain('PingFang SC')
    expect(importedFontFamily('abc-123')).toBe('ripple-writer-font-abc-123')
    expect(writerFontStack('imported:abc-123')).toContain('ripple-writer-font-abc-123')
  })
})

describe('useWriterTypography', () => {
  beforeEach(() => {
    getSetting.mockReset()
    getSetting.mockReturnValue(null)
    setSetting.mockReset()
  })

  it('loads defaults when no setting is stored', () => {
    const typography = useWriterTypography()

    expect(typography.typography.value).toEqual(DEFAULT_WRITER_TYPOGRAPHY)
  })

  it('maps settings to CSS variables', () => {
    const typography = useWriterTypography()

    expect(typography.style.value['--writer-font-family']).toContain('PingFang SC')
    expect(typography.style.value['--writer-font-size']).toBe('18px')
    expect(typography.style.value['--writer-font-weight']).toBe('400')
    expect(typography.style.value['--writer-letter-spacing']).toBe('0em')
    expect(typography.style.value['--writer-content-width']).toBe('1400px')
    expect(typography.style.value['--writer-first-line-indent']).toBe('2em')
    expect(typography.style.value['--writer-rule-thickness']).toBe('1px')
    expect(typography.style.value['--writer-rule-color']).toContain('var(--ripple-border)')
    expect(typography.style.value['--writer-rule-offset']).toBe('0px')
    expect(typography.style.value['--writer-caret-color']).toBe('var(--ripple-accent)')
  })

  it('upgrades the legacy 760px default width', () => {
    getSetting.mockReturnValue(
      JSON.stringify({
        fontSize: 18,
        lineHeight: 1.9,
        contentWidth: 760,
        paragraphSpacing: 0,
        firstLineIndent: true,
      }),
    )

    const typography = useWriterTypography()

    expect(typography.typography.value.contentWidth).toBe(1400)
  })

  it('uses the serif stack and removes indent when configured', () => {
    const typography = useWriterTypography()

    typography.update({
      ...DEFAULT_WRITER_TYPOGRAPHY,
      fontFamily: 'serif',
      firstLineIndent: false,
    })

    expect(typography.style.value['--writer-font-family']).toContain('Songti SC')
    expect(typography.style.value['--writer-first-line-indent']).toBe('0')
  })

  it('resolves custom rule and caret colors', () => {
    const typography = useWriterTypography()

    typography.update({
      ...DEFAULT_WRITER_TYPOGRAPHY,
      ruleTone: 'custom',
      ruleColor: '#112233',
      ruleOpacity: 0.5,
      caretTone: 'custom',
      caretColor: '#445566',
      ruleNearText: true,
    })

    expect(typography.style.value['--writer-rule-color']).toBe('rgba(17, 34, 51, 0.5)')
    expect(typography.style.value['--writer-caret-color']).toBe('#445566')
    expect(typography.style.value['--writer-rule-offset']).toBe('4px')
  })

  it('persists updates and normalizes them', () => {
    const typography = useWriterTypography()

    typography.update({ ...DEFAULT_WRITER_TYPOGRAPHY, fontSize: 99, firstLineIndent: true })

    expect(typography.typography.value.fontSize).toBe(28)
    expect(typography.typography.value.firstLineIndent).toBe(true)
    expect(setSetting).toHaveBeenCalledWith(
      'ui.writer.typography',
      JSON.stringify(typography.typography.value),
    )
  })
})
