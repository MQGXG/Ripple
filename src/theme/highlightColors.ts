export type HighlightColorName = 'yellow' | 'green' | 'blue' | 'pink'

export interface HighlightColor {
  name: HighlightColorName
  hex: string
}

/**
 * 高亮色的唯一来源。UI 色块与 epub.js SVG 都从这里取色，
 * 后续做主题切换时只需在这里按主题返回不同色值。
 */
export const highlightColorNames: HighlightColorName[] = ['yellow', 'green', 'blue', 'pink']

export const highlightColors: HighlightColor[] = [
  { name: 'yellow', hex: '#f6d365' },
  { name: 'green', hex: '#9fd8a0' },
  { name: 'blue', hex: '#9ec9f0' },
  { name: 'pink', hex: '#f3a6c0' },
]

export function highlightHex(name: string): string {
  return highlightColors.find((color) => color.name === name)?.hex ?? highlightColors[0].hex
}
