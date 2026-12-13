import type { HighlightColorName } from './highlightColors'
import { chromePaletteVars, type ChromeSettings } from './chromeVars'
import {
  contrastRatio,
  isDarkColor,
  mixHex,
  normalizeHexColor,
  pickContrastingText,
  pickOnAccent,
} from './colorMath'

export type ReaderPaletteThemeSide = 'light' | 'dark'

export interface ReaderPaletteColors {
  background: string
  surface: string
  surfaceMuted: string
  text: string
  mutedText: string
  heading: string
  accent: string
  onAccent: string
  border: string
  selection: string
  highlight: Record<HighlightColorName, string>
}

export interface ReaderPalette {
  id: string
  name: string
  description: string
  light: ReaderPaletteColors
  dark: ReaderPaletteColors
}

export const defaultReaderPaletteId = 'paper'

/**
 * 阅读器专用配色。与应用皮肤分开：
 * 应用可以继续使用水墨皮肤，阅读页可以单独保持纸面、护眼或深色。
 */
export const readerPalettes: ReaderPalette[] = [
  {
    id: 'paper',
    name: '宣纸',
    description: '暖白纸面，墨色正文。',
    light: {
      background: '#f7f3e8',
      surface: '#fffaf0',
      surfaceMuted: '#e9e2d4',
      text: '#29241d',
      mutedText: '#6e665a',
      heading: '#65462f',
      accent: '#49636d',
      onAccent: '#f7f3e8',
      border: '#ddd3c3',
      selection: '#e7dcc6',
      highlight: {
        yellow: '#e8c96b',
        green: '#a8c98f',
        blue: '#9dc1dc',
        pink: '#e5a8b8',
      },
    },
    dark: {
      background: '#1b1916',
      surface: '#24211d',
      surfaceMuted: '#302b25',
      text: '#e6dfd2',
      mutedText: '#a69d8e',
      heading: '#d4b38c',
      accent: '#8eaab4',
      onAccent: '#151310',
      border: '#3a352e',
      selection: '#3c352a',
      highlight: {
        yellow: '#6f5b2d',
        green: '#4d6544',
        blue: '#466178',
        pink: '#6f4654',
      },
    },
  },
  {
    id: 'eye',
    name: '青禾',
    description: '柔和青绿，适合长时间阅读。',
    light: {
      background: '#e7eedf',
      surface: '#f2f6ec',
      surfaceMuted: '#d5e0cc',
      text: '#263024',
      mutedText: '#657160',
      heading: '#3f5d43',
      accent: '#4d7354',
      onAccent: '#f5f7f2',
      border: '#cdd9c2',
      selection: '#d5e2ca',
      highlight: {
        yellow: '#d8c56f',
        green: '#9ec58f',
        blue: '#9bbfce',
        pink: '#d6a7b5',
      },
    },
    dark: {
      background: '#181d18',
      surface: '#202720',
      surfaceMuted: '#2b362a',
      text: '#dce5d7',
      mutedText: '#98a493',
      heading: '#a9c6a3',
      accent: '#86a98a',
      onAccent: '#121612',
      border: '#334033',
      selection: '#2b362a',
      highlight: {
        yellow: '#6d5d2e',
        green: '#4a6748',
        blue: '#45616b',
        pink: '#6d4b56',
      },
    },
  },
  {
    id: 'ink',
    name: '墨色',
    description: '低饱和灰墨，安静克制。',
    light: {
      background: '#f1f1ee',
      surface: '#fafaf7',
      surfaceMuted: '#e2e3df',
      text: '#202326',
      mutedText: '#666b70',
      heading: '#30363b',
      accent: '#4f6873',
      onAccent: '#f7f7f4',
      border: '#d5d6d3',
      selection: '#dce0e2',
      highlight: {
        yellow: '#e5cc77',
        green: '#9abf99',
        blue: '#94bcd6',
        pink: '#d9a5b6',
      },
    },
    dark: {
      background: '#121416',
      surface: '#1a1d20',
      surfaceMuted: '#273035',
      text: '#d8dcdf',
      mutedText: '#8f979d',
      heading: '#b9c2c8',
      accent: '#8ea9b4',
      onAccent: '#101214',
      border: '#2f3539',
      selection: '#273035',
      highlight: {
        yellow: '#6d5b31',
        green: '#4a664b',
        blue: '#426079',
        pink: '#6d4958',
      },
    },
  },
  {
    id: 'snow',
    name: '雪白',
    description: '纯白底，适合明亮环境。',
    light: {
      background: '#ffffff',
      surface: '#f8f9fa',
      surfaceMuted: '#eef0f2',
      text: '#1d2024',
      mutedText: '#697079',
      heading: '#2f3942',
      accent: '#4a6572',
      onAccent: '#ffffff',
      border: '#e2e4e7',
      selection: '#dde6eb',
      highlight: {
        yellow: '#f2d778',
        green: '#a7d0a8',
        blue: '#a3cae8',
        pink: '#e8adc3',
      },
    },
    dark: {
      background: '#101214',
      surface: '#171a1d',
      surfaceMuted: '#243039',
      text: '#e7eaed',
      mutedText: '#9aa2aa',
      heading: '#cbd2d8',
      accent: '#9bb4c0',
      onAccent: '#0e1113',
      border: '#2b3035',
      selection: '#243039',
      highlight: {
        yellow: '#74602c',
        green: '#4e6e50',
        blue: '#476887',
        pink: '#734b5c',
      },
    },
  },
]

export function findReaderPalette(id: string): ReaderPalette {
  return readerPalettes.find((palette) => palette.id === id) ?? readerPalettes[0]
}

export function resolveReaderPalette(
  id: string,
  themeSide: ReaderPaletteThemeSide,
): ReaderPaletteColors {
  const palette = findReaderPalette(id)
  return themeSide === 'dark' ? palette.dark : palette.light
}

export function deriveCustomBackgroundPalette(
  base: ReaderPaletteColors,
  background: string,
): ReaderPaletteColors {
  const bg = normalizeHexColor(background, base.background)
  const dark = isDarkColor(bg)
  const text = pickContrastingText(bg)
  const accent =
    contrastRatio(bg, base.accent) >= 3
      ? base.accent
      : dark
        ? mixHex(bg, '#ffffff', 0.68)
        : mixHex(bg, '#1f1a14', 0.68)

  return {
    ...base,
    background: bg,
    surface: dark ? mixHex(bg, '#ffffff', 0.08) : mixHex(bg, '#ffffff', 0.55),
    surfaceMuted: mixHex(bg, text, 0.1),
    text,
    mutedText: mixHex(text, bg, 0.45),
    heading: mixHex(text, accent, 0.35),
    accent,
    onAccent: pickOnAccent(accent),
    border: mixHex(text, bg, 0.78),
    selection: mixHex(bg, accent, 0.22),
  }
}

/** 自定义正文色时，重推次要文字、标题与边框，保留纸面与强调色。 */
export function deriveCustomTextPalette(
  base: ReaderPaletteColors,
  text: string,
): ReaderPaletteColors {
  const ink = normalizeHexColor(text, base.text)

  return {
    ...base,
    text: ink,
    mutedText: mixHex(ink, base.background, 0.45),
    heading: mixHex(ink, base.accent, 0.35),
    border: mixHex(ink, base.background, 0.78),
  }
}

/** 将阅读配色与浮层派生值映射到语义 token，只作用于阅读页根节点。 */
export function readerPaletteCssVars(
  colors: ReaderPaletteColors,
  chromeSettings?: ChromeSettings,
): Record<string, string> {
  return {
    ...chromePaletteVars(
      {
        canvas: colors.background,
        surface: colors.surface,
        surfaceMuted: colors.surfaceMuted,
        text: colors.text,
        accent: colors.accent,
        border: colors.border,
        onAccent: colors.onAccent,
      },
      chromeSettings,
    ),
    '--ripple-canvas': colors.background,
    '--ripple-surface': colors.surface,
    '--ripple-muted': colors.surfaceMuted,
    '--ripple-text': colors.text,
    '--ripple-border': colors.border,
    '--ripple-accent': colors.accent,
    '--ripple-on-accent': colors.onAccent,
    '--ripple-pdf': colors.background,
    '--ripple-reader-heading': colors.heading,
    '--ripple-reader-muted-text': colors.mutedText,
    '--ripple-reader-selection': colors.selection,
    '--ripple-highlight-yellow': colors.highlight.yellow,
    '--ripple-highlight-green': colors.highlight.green,
    '--ripple-highlight-blue': colors.highlight.blue,
    '--ripple-highlight-pink': colors.highlight.pink,
  }
}
