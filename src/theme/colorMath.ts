export interface RgbColor {
  r: number
  g: number
  b: number
}

const HEX_RE = /^#[0-9a-fA-F]{6}$/

/** 是否为可用的 6 位十六进制颜色；颜色覆盖字段用它区分「有值」与「回到派生色」。 */
export function isHexColor(value: unknown): value is string {
  return typeof value === 'string' && HEX_RE.test(value.trim())
}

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

export interface HsvColor {
  h: number
  s: number
  v: number
}

/** 色相 0–360，饱和度 / 明度 0–1。取色器内部使用。 */
export function rgbToHsv(value: string): HsvColor {
  const { r, g, b } = hexToRgb(value)
  const red = r / 255
  const green = g / 255
  const blue = b / 255
  const max = Math.max(red, green, blue)
  const min = Math.min(red, green, blue)
  const delta = max - min
  let h = 0

  if (delta !== 0) {
    if (max === red) h = ((green - blue) / delta) % 6
    else if (max === green) h = (blue - red) / delta + 2
    else h = (red - green) / delta + 4
    h *= 60
    if (h < 0) h += 360
  }

  return { h, s: max === 0 ? 0 : delta / max, v: max }
}

export function hsvToHex(h: number, s: number, v: number): string {
  const hue = ((h % 360) + 360) % 360
  const saturation = Math.max(0, Math.min(1, s))
  const value = Math.max(0, Math.min(1, v))
  const chroma = value * saturation
  const x = chroma * (1 - Math.abs(((hue / 60) % 2) - 1))
  const m = value - chroma
  let rgb: RgbColor

  if (hue < 60) rgb = { r: chroma, g: x, b: 0 }
  else if (hue < 120) rgb = { r: x, g: chroma, b: 0 }
  else if (hue < 180) rgb = { r: 0, g: chroma, b: x }
  else if (hue < 240) rgb = { r: 0, g: x, b: chroma }
  else if (hue < 300) rgb = { r: x, g: 0, b: chroma }
  else rgb = { r: chroma, g: 0, b: x }

  return rgbToHex({
    r: (rgb.r + m) * 255,
    g: (rgb.g + m) * 255,
    b: (rgb.b + m) * 255,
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
