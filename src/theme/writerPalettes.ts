import { chromePaletteVars, type ChromeSettings } from './chromeVars'
import {
  contrastRatio,
  isDarkColor,
  mixHex,
  normalizeHexColor,
  pickContrastingText,
  pickOnAccent,
} from './colorMath'

/**
 * 码字台专用稿纸配色。与阅读配色、应用皮肤分开：
 * 码字台可以选择「跟随外观」，也可以单独保持自己的纸色与正文色。
 */
export interface WriterPaletteColors {
  canvas: string
  surface: string
  surfaceMuted: string
  text: string
  mutedText: string
  accent: string
  onAccent: string
  border: string
}

export interface WriterPalette {
  id: string
  name: string
  description: string
  colors: WriterPaletteColors
}

export const defaultWriterPaletteId = 'paper'

export const writerPalettes: WriterPalette[] = [
  {
    id: 'paper',
    name: '宣纸',
    description: '暖白纸面，墨色正文。',
    colors: {
      canvas: '#f7f3e8',
      surface: '#fffaf0',
      surfaceMuted: '#e9e2d4',
      text: '#29241d',
      mutedText: '#6e665a',
      accent: '#49636d',
      onAccent: '#f7f3e8',
      border: '#ddd3c3',
    },
  },
  {
    id: 'bamboo',
    name: '青禾',
    description: '柔和青绿，适合长时间码字。',
    colors: {
      canvas: '#e7eedf',
      surface: '#f2f6ec',
      surfaceMuted: '#d5e0cc',
      text: '#263024',
      mutedText: '#657160',
      accent: '#4d7354',
      onAccent: '#f5f7f2',
      border: '#cdd9c2',
    },
  },
  {
    id: 'night',
    name: '夜墨',
    description: '深墨纸面，夜里更安静。',
    colors: {
      canvas: '#1b1916',
      surface: '#24211d',
      surfaceMuted: '#302b25',
      text: '#e6dfd2',
      mutedText: '#a69d8e',
      accent: '#8eaab4',
      onAccent: '#151310',
      border: '#3a352e',
    },
  },
  {
    id: 'snow',
    name: '雪白',
    description: '纯白底，适合明亮环境。',
    colors: {
      canvas: '#ffffff',
      surface: '#f8f9fa',
      surfaceMuted: '#eef0f2',
      text: '#1d2024',
      mutedText: '#697079',
      accent: '#4a6572',
      onAccent: '#ffffff',
      border: '#e2e4e7',
    },
  },
]

export function findWriterPalette(id: string): WriterPalette {
  return writerPalettes.find((palette) => palette.id === id) ?? writerPalettes[0]
}

export function resolveWriterPalette(id: string): WriterPaletteColors {
  return findWriterPalette(id).colors
}

/** 自定义稿纸底色时，正文色与面板色按底色自动推导，保证可读性。 */
export function deriveWriterPaperColors(
  base: WriterPaletteColors,
  paper: string,
): WriterPaletteColors {
  const bg = normalizeHexColor(paper, base.canvas)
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
    canvas: bg,
    surface: dark ? mixHex(bg, '#ffffff', 0.08) : mixHex(bg, '#ffffff', 0.55),
    surfaceMuted: mixHex(bg, text, 0.1),
    text,
    mutedText: mixHex(text, bg, 0.45),
    accent,
    onAccent: pickOnAccent(accent),
    border: mixHex(text, bg, 0.78),
  }
}

/** 自定义正文色时，只重推次要文字与边框，保留纸面与强调色。 */
export function deriveWriterTextColors(
  base: WriterPaletteColors,
  text: string,
): WriterPaletteColors {
  const ink = normalizeHexColor(text, base.text)

  return {
    ...base,
    text: ink,
    mutedText: mixHex(ink, base.canvas, 0.45),
    border: mixHex(ink, base.canvas, 0.78),
  }
}

/** 将稿纸配色与浮层派生值映射到语义 token，只作用于码字台根节点。 */
export function writerPaletteCssVars(
  colors: WriterPaletteColors,
  chromeSettings?: ChromeSettings,
): Record<string, string> {
  return {
    ...chromePaletteVars(
      {
        canvas: colors.canvas,
        surface: colors.surface,
        surfaceMuted: colors.surfaceMuted,
        text: colors.text,
        accent: colors.accent,
        border: colors.border,
        onAccent: colors.onAccent,
      },
      chromeSettings,
    ),
    '--ripple-canvas': colors.canvas,
    '--ripple-surface': colors.surface,
    '--ripple-muted': colors.surfaceMuted,
    '--ripple-text': colors.text,
    '--ripple-border': colors.border,
    '--ripple-accent': colors.accent,
    '--ripple-on-accent': colors.onAccent,
  }
}
