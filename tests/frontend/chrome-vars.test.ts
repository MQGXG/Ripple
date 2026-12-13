import { describe, expect, it } from 'vitest'

import { chromeOpacityLimits, chromePaletteVars, type ChromeSettings } from '@/theme/chromeVars'
import { isDarkColor, mixHex } from '@/theme/colorMath'
import { readerPaletteCssVars, resolveReaderPalette } from '@/theme/readerPalettes'
import { resolveWriterPalette, writerPaletteCssVars } from '@/theme/writerPalettes'

const paper = {
  canvas: '#f7f3e8',
  surface: '#fffaf0',
  surfaceMuted: '#e9e2d4',
  text: '#29241d',
  accent: '#49636d',
  border: '#ddd3c3',
  onAccent: '#f5f7f2',
}

function chromeSettings(overrides: Partial<ChromeSettings> = {}): ChromeSettings {
  return {
    chrome: { opacity: 1, color: null },
    sidebar: { opacity: 1, color: null },
    ...overrides,
  }
}

describe('chromePaletteVars', () => {
  it('keeps chrome surfaces opaque at full chrome opacity', () => {
    const vars = chromePaletteVars(paper)

    expect(vars['--ripple-chrome-surface']).toContain('100%')
    expect(vars['--ripple-chrome-muted']).toContain('100%')
    expect(vars['--ripple-ink']).toBe(paper.text)
  })

  it('makes translucent chrome surfaces when chrome opacity drops', () => {
    const vars = chromePaletteVars(
      paper,
      chromeSettings({
        chrome: { opacity: 0.8, color: null },
        sidebar: { opacity: 0.8, color: null },
      }),
    )

    expect(vars['--ripple-chrome']).toContain(`${paper.canvas} 80%`)
    expect(vars['--ripple-chrome-surface']).toContain(`${paper.surface} 80%`)
    expect(vars['--ripple-chrome-muted']).toContain(`${paper.surfaceMuted} 80%`)
    // 正文纸面本身不受浮层不透明度影响。
    expect(vars['--ripple-canvas']).toBeUndefined()
  })

  it('clamps chrome opacity to the slider range', () => {
    expect(chromeOpacityLimits).toEqual({ min: 0, max: 1, step: 0.05 })
    expect(
      chromePaletteVars(paper, chromeSettings({ chrome: { opacity: -1, color: null } }))[
        '--ripple-chrome-surface'
      ],
    ).toContain('0%')
    expect(
      chromePaletteVars(paper, chromeSettings({ chrome: { opacity: 2, color: null } }))[
        '--ripple-chrome-surface'
      ],
    ).toContain('100%')
  })

  it('lets each surface override its own color and opacity', () => {
    const vars = chromePaletteVars(
      paper,
      chromeSettings({
        chrome: { opacity: 0.5, color: '#112233' },
        sidebar: { opacity: 0, color: '#445566' },
      }),
    )

    expect(vars['--ripple-chrome']).toContain('#112233')
    expect(vars['--ripple-chrome']).toContain('50%')
    expect(vars['--ripple-chrome-sidebar']).toContain('#445566')
    expect(vars['--ripple-chrome-sidebar']).toContain('0%')
    // 文字、边框与强调色始终跟随本页配色，不随表面覆盖变色。
    expect(vars['--ripple-chrome-ink']).toBe(paper.text)
    expect(vars['--ripple-chrome-border']).toBe(paper.border)
    expect(vars['--ripple-chrome-accent']).toBe(paper.accent)
  })

  it('derives danger, sidebar and selection from the paper side', () => {
    const light = chromePaletteVars(paper)
    const night = chromePaletteVars({ ...paper, canvas: '#1b1916', text: '#e6dfd2' })

    expect(isDarkColor('#1b1916')).toBe(true)
    expect(light['--ripple-danger']).toBe('#b42318')
    expect(night['--ripple-danger']).toBe('#ff8a80')
    expect(light['--ripple-chrome-sidebar']).toContain(
      `${mixHex(paper.canvas, paper.text, 0.06)} 100%`,
    )
    expect(light['--ripple-selection']).toBe(mixHex(paper.canvas, paper.accent, 0.24))
    expect(light['--ripple-danger-soft']).not.toBe(night['--ripple-danger-soft'])
  })
})

describe('page palette css vars include chrome derivations', () => {
  it('reader palette replays body and chrome values on the reader root', () => {
    const colors = resolveReaderPalette('paper', 'light')
    const vars = readerPaletteCssVars(
      colors,
      chromeSettings({
        chrome: { opacity: 0.75, color: null },
        sidebar: { opacity: 0.6, color: null },
      }),
    )

    expect(vars['--ripple-canvas']).toBe(colors.background)
    expect(vars['--ripple-text']).toBe(colors.text)
    expect(vars['--ripple-surface']).toBe(colors.surface)
    expect(vars['--ripple-chrome-surface']).toContain('75%')
    expect(vars['--ripple-chrome-sidebar']).toContain('60%')
    expect(vars['--ripple-ink']).toBe(colors.text)
    expect(vars['--ripple-selection']).toBeTruthy()
  })

  it('writer palette replays body and chrome values on the writer root', () => {
    const colors = resolveWriterPalette('night')
    const vars = writerPaletteCssVars(
      colors,
      chromeSettings({
        chrome: { opacity: 0.9, color: null },
        sidebar: { opacity: 0.4, color: null },
      }),
    )

    expect(vars['--ripple-canvas']).toBe(colors.canvas)
    expect(vars['--ripple-text']).toBe(colors.text)
    expect(vars['--ripple-surface']).toBe(colors.surface)
    expect(vars['--ripple-chrome-surface']).toContain('90%')
    expect(vars['--ripple-chrome-sidebar']).toContain('40%')
    expect(vars['--ripple-danger']).toBe('#ff8a80')
  })
})
