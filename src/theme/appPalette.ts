import { mixHex } from './colorMath'
import type { HighlightColorName } from './highlightColors'
import type { ReaderPaletteColors } from './readerPalettes'

/**
 * 设置 · 外观的主题色，与 tokens.css 的语义值一一对应。
 * 阅读器 / 码字台选择「跟随设置 · 外观」时，正文、浮层、侧边栏与背景图
 * 都取这一套，不再使用本页的阅读配色或稿纸配色。
 * 取值由 tests/frontend/app-palette.test.ts 对照 tokens.css 校验，改 token 时同步这里。
 */
interface AppThemeColors {
  background: string
  surface: string
  surfaceMuted: string
  text: string
  accent: string
  border: string
  onAccent: string
  highlight: Record<HighlightColorName, string>
}

const appThemeColors: Record<'light' | 'dark', AppThemeColors> = {
  light: {
    background: '#f7f4ec',
    surface: '#ffffff',
    surfaceMuted: '#e6e2d8',
    text: '#1f2328',
    accent: '#4a6572',
    border: '#d2cec5',
    onAccent: '#f7f4ec',
    highlight: {
      yellow: '#f6d365',
      green: '#9fd8a0',
      blue: '#9ec9f0',
      pink: '#f3a6c0',
    },
  },
  dark: {
    background: '#16181b',
    surface: '#1e2125',
    surfaceMuted: '#262a2f',
    text: '#e8e6e1',
    accent: '#7fa0ad',
    border: '#34383e',
    onAccent: '#101214',
    highlight: {
      yellow: '#8a6d2f',
      green: '#4f7a52',
      blue: '#4a6f8f',
      pink: '#8a4d63',
    },
  },
}

function toReaderPalette(colors: AppThemeColors): ReaderPaletteColors {
  return {
    ...colors,
    mutedText: mixHex(colors.text, colors.background, 0.45),
    heading: mixHex(colors.text, colors.accent, 0.35),
    selection: mixHex(colors.background, colors.accent, 0.24),
  }
}

const palettes: Record<'light' | 'dark', ReaderPaletteColors> = {
  light: toReaderPalette(appThemeColors.light),
  dark: toReaderPalette(appThemeColors.dark),
}

/** 跟随设置 · 外观时，阅读器正文与高亮使用的具体色值。 */
export function resolveAppReaderPalette(side: 'light' | 'dark'): ReaderPaletteColors {
  return palettes[side]
}

/** 设置 · 外观的原始语义色，供测试对照 tokens.css。 */
export function appThemeTokenColors(side: 'light' | 'dark'): AppThemeColors {
  return appThemeColors[side]
}
