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
  normalizeWriterTypography,
  useWriterTypography,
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
        firstLineIndent: false,
      }),
    ).toMatchObject({
      fontSize: 14,
      lineHeight: 2.4,
      contentWidth: 520,
      paragraphSpacing: 0,
    })
  })

  it('keeps valid values and rejects invalid enum / boolean values', () => {
    expect(
      normalizeWriterTypography({
        fontFamily: 'serif',
        fontSize: 22,
        lineHeight: 1.8,
        contentWidth: 840,
        paragraphSpacing: 1.25,
        firstLineIndent: 'yes',
        ruledLines: 'yes',
        ruleStyle: 'wave',
      }),
    ).toEqual({
      fontFamily: 'serif',
      fontSize: 22,
      lineHeight: 1.8,
      contentWidth: 840,
      paragraphSpacing: 1.25,
      firstLineIndent: true,
      ruledLines: true,
      ruleStyle: 'dashed',
      ruleThickness: 1,
      ruleTone: 'border',
    })
  })

  it('falls back to sans for unknown font families', () => {
    expect(normalizeWriterTypography({ fontFamily: 'mono' }).fontFamily).toBe('sans')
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
    expect(typography.style.value['--writer-content-width']).toBe('1400px')
    expect(typography.style.value['--writer-first-line-indent']).toBe('2em')
    expect(typography.style.value['--writer-rule-thickness']).toBe('1px')
    expect(typography.style.value['--writer-rule-color']).toBe('var(--ripple-border)')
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
