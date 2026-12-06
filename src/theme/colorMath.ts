export interface RgbColor {
  r: number
  g: number
  b: number
}

const HEX_RE = /^#[0-9a-fA-F]{6}$/

/** 推导自定义背景配色时使用的基准墨色、纸色与纯黑纯白。 */
const INK = '#29241d'
const PAPER = '#f5efe4'
const BLACK = '#000000'
const WHITE = '#ffffff'

export function normalizeHexColor(value: unknown, fallback: string): string {
  if (typeof value !== 'string') return fallback
  const trimmed = value.trim()
  return HEX_RE.test(trimmed) ? trimmed.toLowerCase() : fallback
}

export function hexToRgb(value: string): RgbColor {
  const normalized = normalizeHexColor(value, '#000000')
  return {
    r: Number.parseInt(normalized.slice(1, 3), 16),
    g: Number.parseInt(normalized.slice(3, 5), 16),
    b: Number.parseInt(normalized.slice(5, 7), 16),
  }
}

export function rgbToHex({ r, g, b }: RgbColor): string {
  const channel = (value: number) =>
    Math.max(0, Math.min(255, Math.round(value)))
      .toString(16)
      .padStart(2, '0')
  return `#${channel(r)}${channel(g)}${channel(b)}`
}

export function mixHex(first: string, second: string, amount: number): string {
  const ratio = Math.max(0, Math.min(1, amount))
  const a = hexToRgb(first)
  const b = hexToRgb(second)
  return rgbToHex({
    r: a.r + (b.r - a.r) * ratio,
    g: a.g + (b.g - a.g) * ratio,
    b: a.b + (b.b - a.b) * ratio,
  })
}

function channelLuminance(value: number): number {
  const channel = value / 255
  return channel <= 0.03928 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4
}

export function relativeLuminance(value: string): number {
  const { r, g, b } = hexToRgb(value)
  return 0.2126 * channelLuminance(r) + 0.7152 * channelLuminance(g) + 0.0722 * channelLuminance(b)
}

export function contrastRatio(first: string, second: string): number {
  const a = relativeLuminance(first)
  const b = relativeLuminance(second)
  const lighter = Math.max(a, b)
  const darker = Math.min(a, b)
  return (lighter + 0.05) / (darker + 0.05)
}

export function isDarkColor(value: string): boolean {
  return relativeLuminance(value) < 0.32
}

export function pickContrastingText(background: string): string {
  const darkContrast = contrastRatio(background, INK)
  const lightContrast = contrastRatio(background, PAPER)

  if (darkContrast >= lightContrast) {
    return darkContrast >= 4.5 ? INK : BLACK
  }

  return lightContrast >= 4.5 ? PAPER : WHITE
}

export function pickOnAccent(accent: string): string {
  return contrastRatio(accent, WHITE) >= contrastRatio(accent, INK) ? WHITE : INK
}
