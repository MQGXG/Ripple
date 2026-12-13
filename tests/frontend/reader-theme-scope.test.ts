import fs from 'node:fs'
import path from 'node:path'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  applyContentColors,
  defaultContentColorSettings,
} from '@/features/reader/services/termHighlights'
import { readerPaletteCssVars, resolveReaderPalette } from '@/theme/readerPalettes'

const tokens = fs.readFileSync(path.resolve('src/styles/tokens.css'), 'utf8')

class FakeHighlight {
  ranges: Range[]

  constructor(...ranges: Range[]) {
    this.ranges = ranges
  }
}

function styleOf(color: string) {
  return {
    length: 1,
    item: (index: number) => (index === 0 ? '--ripple-term-jade' : ''),
    getPropertyValue: (name: string) => (name === '--ripple-term-jade' ? color : ''),
  }
}

describe('阅读器局部主题作用域', () => {
  beforeEach(() => {
    Object.defineProperty(window, 'CSS', {
      value: { highlights: new Map<string, unknown>() },
      configurable: true,
    })
    Object.defineProperty(window, 'Highlight', { value: FakeHighlight, configurable: true })
  })

  afterEach(() => {
    vi.restoreAllMocks()
    document.querySelectorAll('style[data-ripple-term-style]').forEach((node) => node.remove())
  })

  it('语义 token 的深浅两侧都覆盖阅读页局部作用域', () => {
    expect(tokens).toContain("[data-reader-theme='light']")
    expect(tokens).toContain("[data-reader-theme='dark']")
    expect(tokens).toContain('color-scheme: dark')
    expect(tokens).toContain('--ripple-term-cinnabar')
    expect(tokens).toContain('--book-face')
    expect(tokens).toContain('--shadow-focus')

    // 遮罩变量只在 :root 定义，避免阅读页局部覆盖挡掉从 html 继承的值。
    const rootOnly = tokens.match(/:root \{\s*--appearance-scrim: 50%;/)

    expect(rootOnly).toBeTruthy()
    expect(tokens).toContain('[data-reader-theme')
  })

  it('阅读配色仍映射回同一批语义 token', () => {
    const vars = readerPaletteCssVars(resolveReaderPalette('paper', 'light'))

    expect(Object.keys(vars).length).toBeGreaterThan(10)
    expect(Object.keys(vars).every((key) => key.startsWith('--ripple-'))).toBe(true)
    expect(vars['--ripple-canvas']).toBe('#f7f3e8')
  })

  it('术语色从阅读页根节点取，而不是固定读 :root', () => {
    const pageRoot = document.createElement('section')
    pageRoot.dataset.readerTheme = 'light'
    const root = document.createElement('div')
    root.innerHTML = '<p>一</p>'
    document.body.append(pageRoot, root)

    const local = styleOf('#123456')
    const global = styleOf('#abcdef')
    vi.spyOn(window, 'getComputedStyle').mockImplementation((element) =>
      element === pageRoot ? (local as unknown as CSSStyleDeclaration) : (global as unknown as CSSStyleDeclaration),
    )

    const styleNode = () => document.querySelector<HTMLStyleElement>('style[data-ripple-term-style]')

    applyContentColors(root, [], { ...defaultContentColorSettings, enabled: true })
    expect(styleNode()?.textContent).toContain('#abcdef')

    applyContentColors(root, [], { ...defaultContentColorSettings, enabled: true }, pageRoot)
    expect(styleNode()?.textContent).toContain('#123456')
    expect(styleNode()?.textContent).not.toContain('#abcdef')

    pageRoot.remove()
    root.remove()
  })
})
