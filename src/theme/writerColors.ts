import { hexToRgb, normalizeHexColor } from '@/theme/colorMath'

/** 稿纸线条与光标的自定义色板。集中放在 theme 层，页面不写裸色值。 */
export const writerRulePalette = [
  '#5f7f8f',
  '#6f8a75',
  '#a58a6f',
  '#9c7a8c',
  '#7f8a94',
  '#7d9fc0',
  '#b3a15f',
  '#6f6a8f',
] as const

export const writerCaretPalette = [
  '#5f7f8f',
  '#2f3336',
  '#a5523f',
  '#4f7a58',
  '#7d5f96',
  '#b08a3e',
  '#3f6f8f',
  '#8c4a5f',
] as const

export const writerSensitivePalette = [
  '#e6b84a',
  '#e08a4f',
  '#d9534f',
  '#d16ba5',
  '#8e7cc3',
  '#5b8ff9',
  '#5fa777',
  '#8a9099',
] as const

export const writerCharacterPalette = [
  '#5b8ff9',
  '#5fa777',
  '#d16ba5',
  '#e08a4f',
  '#8e7cc3',
  '#7d9fc0',
  '#b3a15f',
  '#9c7a8c',
] as const

export const defaultWriterRuleColor = writerRulePalette[0]
export const defaultWriterCaretColor = writerCaretPalette[0]
export const defaultWriterSensitiveColor = writerSensitivePalette[0]
export const defaultWriterCharacterColor = writerCharacterPalette[0]

export function normalizeWriterColor(value: unknown, fallback: string): string {
  return normalizeHexColor(value, fallback)
}

export function writerRgba(value: string, alpha: number): string {
  const { r, g, b } = hexToRgb(value)
  const safeAlpha = Math.max(0, Math.min(1, alpha))
  return `rgba(${r}, ${g}, ${b}, ${safeAlpha})`
}
