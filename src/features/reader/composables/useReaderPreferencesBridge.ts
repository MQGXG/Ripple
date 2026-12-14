import { computed } from 'vue'
import { resolveAppReaderPalette } from '@/theme/appPalette'
import {
  deriveCustomBackgroundPalette,
  deriveCustomTextPalette,
  readerPaletteCssVars,
  resolveReaderPalette,
} from '@/theme/readerPalettes'
import { highlightColorNames } from '@/theme/highlightColors'
import type { ChromeSettings } from '@/theme/chromeVars'
import { hexToRgb, mixHex } from '@/theme/colorMath'
import type { ReaderBackground } from '@/types/app'
import { backgroundSlotStyle } from '@/features/reader/services/readerBackground'
import type { ReaderContentStyle } from '@/features/reader/services/readerAdapter'
import { readerFontStack } from '@/features/reader/services/readerStyles'
import { useReaderPreferences } from '@/features/reader/services/readerPreferences'

interface ReaderPreferencesBridgeOptions {
  companion: boolean
  effectiveTheme: { readonly value: 'light' | 'dark' }
  backgroundEffective: { readonly value: ReaderBackground }
  appearanceBackgroundUrl: { readonly value: string | null }
  /** 应用外观的遮罩不透明度，与设置页「背景浓度」同源。 */
  appearanceScrim: { readonly value: number }
}

function rgbaColor(hex: string, alpha: number): string {
  const { r, g, b } = hexToRgb(hex)
  return `rgba(${r}, ${g}, ${b}, ${alpha})`
}

/**
 * 阅读偏好在页面侧的派生胶水：把偏好、主题与背景合成为阅读器样式。
 * 只做派生，不新增业务逻辑，保持与拆分前的计算口径一致。
 *
 * 外观只分一个大类：
 * - 跟随设置·外观：主题色、浮层、侧边栏与背景图四项都取应用外观，本页不注入颜色。
 * - 独立：四项都归阅读页自己的配色与背景图，不受应用浅深色与背景影响。
 */
export function useReaderPreferencesBridge(options: ReaderPreferencesBridgeOptions) {
  const { companion, effectiveTheme, backgroundEffective, appearanceBackgroundUrl, appearanceScrim } =
    options
  const { preferences, updatePreferences, resetPreferences } = useReaderPreferences()

  const followAppearance = computed(() => preferences.value.appearanceMode === 'follow')
  const readerThemeSide = computed<'light' | 'dark'>(() =>
    followAppearance.value ? effectiveTheme.value : preferences.value.appearanceSide,
  )
  const backgroundSlot = computed(() =>
    !followAppearance.value && backgroundEffective.value.enabled
      ? backgroundEffective.value[readerThemeSide.value]
      : null,
  )
  const readerBackgroundActive = computed(() => Boolean(backgroundSlot.value?.relativePath))
  const baseReaderPalette = computed(() =>
    followAppearance.value
      ? resolveAppReaderPalette(readerThemeSide.value)
      : resolveReaderPalette(preferences.value.paletteId, readerThemeSide.value),
  )
  const readerPalette = computed(() => {
    let palette = baseReaderPalette.value

    // 跟随外观是纯镜像，本页自定义纸色 / 正文色不参与。
    if (followAppearance.value) return palette

    if (preferences.value.customBackgroundEnabled) {
      palette = deriveCustomBackgroundPalette(
        palette,
        mixHex(
          baseReaderPalette.value.background,
          preferences.value.customBackgroundColor,
          preferences.value.customBackgroundOpacity,
        ),
      )
    }
    if (preferences.value.customTextEnabled) {
      palette = deriveCustomTextPalette(palette, preferences.value.customTextColor)
    }

    return palette
  })
  const appearanceBackgroundActive = computed(
    () => followAppearance.value && Boolean(appearanceBackgroundUrl.value),
  )
  const backgroundActive = computed(
    () => readerBackgroundActive.value || appearanceBackgroundActive.value,
  )
  const backgroundLayerStyle = computed(() => {
    if (readerBackgroundActive.value) return backgroundSlotStyle(backgroundSlot.value)

    if (!appearanceBackgroundActive.value || !appearanceBackgroundUrl.value) return null

    // 跟随外观时直接使用设置·外观的背景图；遮罩浓度与「背景浓度」同源，不再另设下限。
    const scrim = rgbaColor(baseReaderPalette.value.background, appearanceScrim.value)

    return {
      backgroundImage: `linear-gradient(${scrim}, ${scrim}), url("${appearanceBackgroundUrl.value}")`,
      backgroundSize: 'cover',
      backgroundPosition: 'center',
      backgroundRepeat: 'no-repeat',
    }
  })
  const chromeSettings = computed<ChromeSettings>(() => ({
    chrome: { color: preferences.value.chromeColor, opacity: preferences.value.chromeOpacity },
    sidebar: { color: preferences.value.sidebarColor, opacity: preferences.value.sidebarOpacity },
  }))
  /**
   * 跟随外观时不在页面根节点注入任何颜色，直接继承应用 token；
   * 独立配置时把本页配色与浮层 / 侧边栏设置写到根节点。
   */
  const readerThemeVars = computed<Record<string, string>>(() => {
    if (followAppearance.value) {
      return { backgroundColor: readerPalette.value.background }
    }

    return {
      ...readerPaletteCssVars(readerPalette.value, chromeSettings.value),
      backgroundColor: readerPalette.value.background,
    }
  })
  const chromeTopInset = computed(() => (companion ? 36 : preferences.value.chromePinned ? 56 : 0))
  const chromeBottomInset = computed(() =>
    companion ? 34 : preferences.value.chromePinned ? 44 : 0,
  )
  const readerContentStyle = computed<ReaderContentStyle>(() => ({
    background: readerPalette.value.background,
    text: readerPalette.value.text,
    heading: readerPalette.value.heading,
    accent: readerPalette.value.accent,
    selection: readerPalette.value.selection,
    fontFamily: readerFontStack(preferences.value.fontFamily),
    fontSize: preferences.value.fontSize,
    fontWeight: preferences.value.fontWeight,
    overrideBookFont: preferences.value.overrideBookFont,
    letterSpacing: preferences.value.letterSpacing,
    lineHeight: preferences.value.lineHeight,
    pageWidth: preferences.value.pageWidth,
    horizontalInset: preferences.value.horizontalInset,
    verticalInset: preferences.value.verticalInset,
    paragraphSpacing: preferences.value.paragraphSpacing,
    firstLineIndent: preferences.value.firstLineIndent,
    wordSpacing: preferences.value.wordSpacing,
    textAlign: preferences.value.textAlign,
    cjkWrapOptimize: preferences.value.cjkWrapOptimize,
    hideScrollbar: preferences.value.hideScrollbar,
    transparentBackground: backgroundActive.value,
    // EPUB iframe 的顶部 / 底部留白与 TXT / PDF 对齐，避免悬浮状态栏遮住首尾行。
    topInset: chromeTopInset.value + preferences.value.verticalInset + 16,
    bottomInset: chromeBottomInset.value + preferences.value.verticalInset + 16,
  }))
  const readerTextStyle = computed(() => ({
    fontFamily: readerContentStyle.value.fontFamily,
    fontSize: `${readerContentStyle.value.fontSize}px`,
    fontWeight: String(readerContentStyle.value.fontWeight),
    letterSpacing: `${readerContentStyle.value.letterSpacing}px`,
    wordSpacing: `${readerContentStyle.value.wordSpacing}px`,
    lineHeight: String(readerContentStyle.value.lineHeight),
    textAlign: readerContentStyle.value.textAlign,
    overflowWrap: readerContentStyle.value.cjkWrapOptimize
      ? ('break-word' as const)
      : ('normal' as const),
    lineBreak: readerContentStyle.value.cjkWrapOptimize ? ('strict' as const) : undefined,
  }))
  const textViewerStyle = computed(() => ({
    paddingTop: `${16 + preferences.value.verticalInset}px`,
    paddingBottom: `${chromeBottomInset.value + 16 + preferences.value.verticalInset}px`,
    paddingLeft: `${preferences.value.horizontalInset}px`,
    paddingRight: `${preferences.value.horizontalInset}px`,
    overflowAnchor: 'none' as const,
  }))
  const pdfViewerStyle = computed(() => ({
    paddingTop: `${chromeTopInset.value + 16 + preferences.value.verticalInset}px`,
    paddingBottom: `${chromeBottomInset.value + 16 + preferences.value.verticalInset}px`,
  }))
  const readerHighlights = computed(() =>
    highlightColorNames.map((name) => ({ name, hex: readerPalette.value.highlight[name] })),
  )

  return {
    preferences,
    updatePreferences,
    resetPreferences,
    followAppearance,
    readerThemeSide,
    backgroundSlot,
    backgroundActive,
    backgroundLayerStyle,
    readerPalette,
    readerThemeVars,
    chromeTopInset,
    chromeBottomInset,
    readerContentStyle,
    readerTextStyle,
    textViewerStyle,
    pdfViewerStyle,
    readerHighlights,
  }
}
