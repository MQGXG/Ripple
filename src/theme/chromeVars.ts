import { isDarkColor, mixHex } from './colorMath'

/**
 * 浮层 / 侧边栏共用的派生语义值。
 * 阅读配色与稿纸配色各有一套色值，但浮层与侧边栏的默认色
 * 都应由同一组规则从「本页纸色」推导，避免与正文混搭。
 */
export interface ChromeBaseColors {
  canvas: string
  surface: string
  surfaceMuted: string
  text: string
  accent: string
  border: string
  onAccent: string
}

/** 单个表面（浮层或侧边栏）的颜色覆盖与不透明度。 */
export interface ChromeSurfaceSetting {
  /** 0% 为无颜色（全透明），100% 为不透明。 */
  opacity: number
  /** 为空时使用派生色；设为任意色值即覆盖。 */
  color: string | null
}

export interface ChromeSettings {
  chrome: ChromeSurfaceSetting
  sidebar: ChromeSurfaceSetting
}

const DANGER_LIGHT = '#b42318'
const DANGER_DARK = '#ff8a80'

export const chromeOpacityLimits = { min: 0, max: 1, step: 0.05 } as const

export function defaultChromeSettings(): ChromeSettings {
  return {
    chrome: { opacity: 1, color: null },
    sidebar: { opacity: 1, color: null },
  }
}

function clampOpacity(opacity: number): number {
  if (!Number.isFinite(opacity)) return 1
  return Math.min(chromeOpacityLimits.max, Math.max(chromeOpacityLimits.min, opacity))
}

function alphaPercent(opacity: number): number {
  return Math.round(clampOpacity(opacity) * 100)
}

function chromeColor(hex: string, alpha: number): string {
  return `color-mix(in srgb, ${hex} ${alpha}%, transparent)`
}

/** 侧边栏默认比纸面略深一点；覆盖颜色时直接用覆盖值。 */
export function defaultSidebarColor(colors: ChromeBaseColors): string {
  return mixHex(colors.canvas, colors.text, 0.06)
}

/**
 * 本页配色下的浮层与侧边栏 token。
 * 正文的 --ripple-canvas / --ripple-text 由页面配色单独提供，
 * 避免一个滑杆把正文纸面也一起改透明。
 */
export function chromePaletteVars(
  colors: ChromeBaseColors,
  settings: ChromeSettings = defaultChromeSettings(),
): Record<string, string> {
  const dark = isDarkColor(colors.canvas)
  const danger = dark ? DANGER_DARK : DANGER_LIGHT
  const chromeBase = settings.chrome.color ?? colors.canvas
  const chromeAlpha = alphaPercent(settings.chrome.opacity)
  const sidebarBase = settings.sidebar.color ?? defaultSidebarColor(colors)
  const sidebarAlpha = alphaPercent(settings.sidebar.opacity)

  // 浮层内的次级表面（菜单、输入框、悬停底色）跟随浮层色，
  // 避免自定义浮层色后内部仍是纸色。
  const surface = settings.chrome.color
    ? mixHex(chromeBase, colors.text, 0.04)
    : colors.surface
  const muted = settings.chrome.color
    ? mixHex(chromeBase, colors.text, 0.09)
    : colors.surfaceMuted

  return {
    '--ripple-chrome': chromeColor(chromeBase, chromeAlpha),
    '--ripple-chrome-surface': chromeColor(surface, chromeAlpha),
    '--ripple-chrome-muted': chromeColor(muted, chromeAlpha),
    '--ripple-chrome-sidebar': chromeColor(sidebarBase, sidebarAlpha),
    '--ripple-chrome-ink': colors.text,
    '--ripple-chrome-border': colors.border,
    '--ripple-chrome-accent': colors.accent,
    '--ripple-chrome-on-accent': colors.onAccent,
    // 阴影、书册材质、选区与稿纸横线都从 --ripple-ink / --ripple-accent 派生。
    '--ripple-ink': colors.text,
    '--ripple-danger': danger,
    '--ripple-danger-soft': mixHex(colors.canvas, danger, dark ? 0.2 : 0.1),
    '--ripple-danger-border': mixHex(colors.canvas, danger, 0.35),
    '--ripple-selection': mixHex(colors.canvas, colors.accent, 0.24),
  }
}
