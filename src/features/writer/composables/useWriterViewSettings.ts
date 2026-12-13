import { ref } from 'vue'

import { getSetting, setSetting, SettingsKeys } from '@/services/settings'
import { isHexColor, normalizeHexColor } from '@/theme/colorMath'
import { chromeOpacityLimits } from '@/theme/chromeVars'
import { defaultWriterPaletteId, writerPalettes, resolveWriterPalette } from '@/theme/writerPalettes'

/** 外观只分一个大类：跟随设置·外观，或使用码字台自己的配色与背景。 */
export type WriterAppearanceMode = 'follow' | 'independent'

export interface WriterViewSettings {
  showSystemTime: boolean
  hideStatusBar: boolean
  showWordSpeed: boolean
  autoLocateDocument: boolean
  /** 跟随设置·外观，或让码字台四项都用自己的配色与背景。 */
  appearanceMode: WriterAppearanceMode
  paletteId: string
  customPaperEnabled: boolean
  customPaperColor: string
  /** 纸色层浓度；低于 1 时可以看到码字台自己的背景图。 */
  customPaperOpacity: number
  customTextEnabled: boolean
  customTextColor: string
  /** 浮层颜色覆盖；空值表示从本页主题色派生。 */
  chromeColor: string | null
  chromeOpacity: number
  /** 侧边栏颜色覆盖；空值表示从本页主题色派生。 */
  sidebarColor: string | null
  sidebarOpacity: number
}

const defaultPalette = resolveWriterPalette(defaultWriterPaletteId)

export const writerPaperOpacityLimits = { min: 0.2, max: 1, step: 0.05 } as const
export const writerChromeOpacityLimits = chromeOpacityLimits

export const DEFAULT_WRITER_VIEW_SETTINGS: WriterViewSettings = {
  showSystemTime: false,
  hideStatusBar: false,
  showWordSpeed: false,
  autoLocateDocument: true,
  appearanceMode: 'follow',
  paletteId: defaultWriterPaletteId,
  customPaperEnabled: false,
  customPaperColor: defaultPalette.canvas,
  customPaperOpacity: 1,
  customTextEnabled: false,
  customTextColor: defaultPalette.text,
  chromeColor: null,
  chromeOpacity: 1,
  sidebarColor: null,
  sidebarOpacity: 1,
}

const STORAGE_KEY = SettingsKeys.writerView

function clamp(value: unknown, min: number, max: number, fallback: number): number {
  if (typeof value !== 'number' || !Number.isFinite(value)) return fallback
  return Math.min(max, Math.max(min, value))
}

function round(value: number, step: number): number {
  return Number((Math.round(value / step) * step).toFixed(2))
}

/** 浮层 / 侧边栏颜色覆盖：空值或非法值表示从本页稿纸配色派生。 */
function normalizeColorOverride(value: unknown): string | null {
  return isHexColor(value)
    ? normalizeHexColor(value, DEFAULT_WRITER_VIEW_SETTINGS.customPaperColor)
    : null
}

export function normalizeWriterViewSettings(raw: unknown): WriterViewSettings {
  if (!raw || typeof raw !== 'object') return { ...DEFAULT_WRITER_VIEW_SETTINGS }

  const value = raw as Record<string, unknown>

  return {
    showSystemTime:
      typeof value.showSystemTime === 'boolean'
        ? value.showSystemTime
        : DEFAULT_WRITER_VIEW_SETTINGS.showSystemTime,
    hideStatusBar:
      typeof value.hideStatusBar === 'boolean'
        ? value.hideStatusBar
        : DEFAULT_WRITER_VIEW_SETTINGS.hideStatusBar,
    showWordSpeed:
      typeof value.showWordSpeed === 'boolean'
        ? value.showWordSpeed
        : DEFAULT_WRITER_VIEW_SETTINGS.showWordSpeed,
    autoLocateDocument:
      typeof value.autoLocateDocument === 'boolean'
        ? value.autoLocateDocument
        : DEFAULT_WRITER_VIEW_SETTINGS.autoLocateDocument,
    appearanceMode:
      value.appearanceMode === 'independent'
        ? 'independent'
        : DEFAULT_WRITER_VIEW_SETTINGS.appearanceMode,
    paletteId:
      typeof value.paletteId === 'string' &&
      writerPalettes.some((palette) => palette.id === value.paletteId)
        ? value.paletteId
        : DEFAULT_WRITER_VIEW_SETTINGS.paletteId,
    customPaperEnabled:
      typeof value.customPaperEnabled === 'boolean'
        ? value.customPaperEnabled
        : DEFAULT_WRITER_VIEW_SETTINGS.customPaperEnabled,
    customPaperColor: normalizeHexColor(
      value.customPaperColor,
      DEFAULT_WRITER_VIEW_SETTINGS.customPaperColor,
    ),
    customPaperOpacity: round(
      clamp(
        value.customPaperOpacity,
        writerPaperOpacityLimits.min,
        writerPaperOpacityLimits.max,
        DEFAULT_WRITER_VIEW_SETTINGS.customPaperOpacity,
      ),
      writerPaperOpacityLimits.step,
    ),
    customTextEnabled:
      typeof value.customTextEnabled === 'boolean'
        ? value.customTextEnabled
        : DEFAULT_WRITER_VIEW_SETTINGS.customTextEnabled,
    customTextColor: normalizeHexColor(
      value.customTextColor,
      DEFAULT_WRITER_VIEW_SETTINGS.customTextColor,
    ),
    chromeColor: normalizeColorOverride(value.chromeColor),
    chromeOpacity: round(
      clamp(
        value.chromeOpacity,
        writerChromeOpacityLimits.min,
        writerChromeOpacityLimits.max,
        DEFAULT_WRITER_VIEW_SETTINGS.chromeOpacity,
      ),
      writerChromeOpacityLimits.step,
    ),
    sidebarColor: normalizeColorOverride(value.sidebarColor),
    sidebarOpacity: round(
      clamp(
        value.sidebarOpacity,
        writerChromeOpacityLimits.min,
        writerChromeOpacityLimits.max,
        DEFAULT_WRITER_VIEW_SETTINGS.sidebarOpacity,
      ),
      writerChromeOpacityLimits.step,
    ),
  }
}

function loadSettings(): WriterViewSettings {
  try {
    const raw = getSetting(STORAGE_KEY)
    return raw
      ? normalizeWriterViewSettings(JSON.parse(raw))
      : { ...DEFAULT_WRITER_VIEW_SETTINGS }
  } catch {
    return { ...DEFAULT_WRITER_VIEW_SETTINGS }
  }
}

export function useWriterViewSettings() {
  const settings = ref<WriterViewSettings>(loadSettings())

  function update(next: WriterViewSettings): void {
    settings.value = normalizeWriterViewSettings(next)
    persist()
  }

  function updatePartial(partial: Partial<WriterViewSettings>): void {
    update({ ...settings.value, ...partial })
  }

  function reset(): void {
    settings.value = { ...DEFAULT_WRITER_VIEW_SETTINGS }
    persist()
  }

  function persist(): void {
    try {
      setSetting(STORAGE_KEY, JSON.stringify(settings.value))
    } catch {
      // 设置写入失败不影响当前会话的显示选项。
    }
  }

  return { settings, update, updatePartial, reset }
}
