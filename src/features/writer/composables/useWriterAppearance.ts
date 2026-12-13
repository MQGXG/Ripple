import { computed } from 'vue'

import { backgroundSlotStyle } from '@/theme/backgroundLayer'
import type { ChromeSettings } from '@/theme/chromeVars'
import { isDarkColor } from '@/theme/colorMath'
import { writerRgba } from '@/theme/writerColors'
import {
  deriveWriterPaperColors,
  deriveWriterTextColors,
  resolveWriterPalette,
  writerPaletteCssVars,
  type WriterPaletteColors,
} from '@/theme/writerPalettes'
import { useWriterBackground } from '@/features/writer/services/writerBackground'
import { useAppearance } from '@/theme/useAppearance'
import type { WriterViewSettings } from './useWriterViewSettings'

/**
 * 码字台配色的派生胶水：把视图设置合成为页面根节点样式。
 *
 * 外观只分一个大类：
 * - 跟随设置·外观：主题色、浮层、侧边栏与背景图都取应用外观，本页不注入颜色，
 *   背景图由应用外壳绘制，页面保持透明。
 * - 独立：四项都归码字台自己的稿纸配色与背景图，不受应用浅深色影响。
 */
export function useWriterAppearance(settings: { readonly value: WriterViewSettings }) {
  const { state: background, load } = useWriterBackground()
  const { effectiveTheme, appearanceSummary } = useAppearance()
  void load()

  const active = computed(() => settings.value.appearanceMode === 'independent')

  const colors = computed<WriterPaletteColors>(() => {
    let palette = resolveWriterPalette(settings.value.paletteId)

    if (settings.value.customPaperEnabled) {
      palette = deriveWriterPaperColors(palette, settings.value.customPaperColor)
    }
    if (settings.value.customTextEnabled) {
      palette = deriveWriterTextColors(palette, settings.value.customTextColor)
    }

    return palette
  })

  /** 独立纸色层；浓度低于 1 时码字台自己的背景图会透出来。 */
  const paperAlpha = computed(() =>
    settings.value.customPaperEnabled ? settings.value.customPaperOpacity : 1,
  )

  const paperBackground = computed(() => writerRgba(colors.value.canvas, paperAlpha.value))

  /** 浅 / 深侧：跟随外观用应用当前侧，独立时按纸色推断（决定背景图槽位）。 */
  const themeSide = computed<'light' | 'dark'>(() =>
    active.value ? (isDarkColor(colors.value.canvas) ? 'dark' : 'light') : effectiveTheme.value,
  )

  const backgroundSide = computed<'light' | 'dark'>(() => themeSide.value)
  const backgroundSlot = computed(() =>
    active.value && background.value.enabled ? background.value[backgroundSide.value] : null,
  )
  const backgroundActive = computed(() => Boolean(backgroundSlot.value?.relativePath))
  const backgroundLayerStyle = computed(() =>
    backgroundActive.value ? backgroundSlotStyle(backgroundSlot.value) : null,
  )

  const chromeSettings = computed<ChromeSettings>(() => ({
    chrome: { color: settings.value.chromeColor, opacity: settings.value.chromeOpacity },
    sidebar: { color: settings.value.sidebarColor, opacity: settings.value.sidebarOpacity },
  }))

  const style = computed<Record<string, string>>(() => {
    // 跟随外观是纯镜像：不注入本页颜色，全部继承应用 token 与外壳背景。
    if (!active.value) return {}

    return {
      ...writerPaletteCssVars(colors.value, chromeSettings.value),
      backgroundColor: paperBackground.value,
    }
  })

  return {
    active,
    appearanceSummary,
    colors,
    paperAlpha,
    themeSide,
    backgroundSide,
    backgroundActive,
    backgroundLayerStyle,
    style,
  }
}
