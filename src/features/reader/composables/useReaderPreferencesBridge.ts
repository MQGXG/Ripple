import { computed } from 'vue'
import {
  deriveCustomBackgroundPalette,
  readerPaletteCssVars,
  resolveReaderPalette,
} from '@/theme/readerPalettes'
import { highlightColorNames } from '@/theme/highlightColors'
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
}

/** 应用背景图铺在阅读配色下面，叠一层高不透明度纸色，保证正文可读。 */
const APPEARANCE_BACKGROUND_SCRIM_ALPHA = 0.72

function rgbaColor(hex: string, alpha: number): string {
  const { r, g, b } = hexToRgb(hex)
  return `rgba(${r}, ${g}, ${b}, ${alpha})`
}

function scrimColor(background: string): string {
  return rgbaColor(background, APPEARANCE_BACKGROUND_SCRIM_ALPHA)
}

/**
 * 阅读偏好在页面侧的派生胶水：把偏好、主题与背景合成为阅读器样式。
 * 只做派生，不新增业务逻辑，保持与拆分前的计算口径一致。
 */
export function useReaderPreferencesBridge(options: ReaderPreferencesBridgeOptions) {
  const { companion, effectiveTheme, backgroundEffective, appearanceBackgroundUrl } = options
  const { preferences, updatePreferences, resetPreferences } = useReaderPreferences()

  const readerThemeSide = computed<'light' | 'dark'>(() =>
    preferences.value.paletteMode === 'follow'
      ? effectiveTheme.value
      : preferences.value.paletteMode,
  )
  const backgroundSlot = computed(() =>
    backgroundEffective.value.enabled ? backgroundEffective.value[readerThemeSide.value] : null,
  )
  const readerBackgroundActive = computed(() => Boolean(backgroundSlot.value?.relativePath))
  const baseReaderPalette = computed(() =>
    resolveReaderPalette(preferences.value.paletteId, readerThemeSide.value),
  )
  const readerPalette = computed(() =>
    preferences.value.customBackgroundEnabled
      ? deriveCustomBackgroundPalette(
          baseReaderPalette.value,
          mixHex(
            baseReaderPalette.value.background,
            preferences.value.customBackgroundColor,
            preferences.value.customBackgroundOpacity,
          ),
        )
      : baseReaderPalette.value,
  )
  const appearanceBackgroundActive = computed(
    () =>
      preferences.value.paletteMode === 'follow' &&
      preferences.value.inheritAppearanceBackground &&
      !readerBackgroundActive.value &&
      Boolean(appearanceBackgroundUrl.value),
  )
  const backgroundActive = computed(
    () => readerBackgroundActive.value || appearanceBackgroundActive.value,
  )
  const backgroundLayerStyle = computed(() => {
    if (readerBackgroundActive.value) return backgroundSlotStyle(backgroundSlot.value)

    if (!appearanceBackgroundActive.value || !appearanceBackgroundUrl.value) return null

    const layers: string[] = []

    if (preferences.value.customBackgroundEnabled) {
      const overlay = rgbaColor(
        preferences.value.customBackgroundColor,
        preferences.value.customBackgroundOpacity,
      )
      layers.push(`linear-gradient(${overlay}, ${overlay})`)
    }

    // 应用背景图垫在阅读配色下面；自定义背景色只作为最上层遮罩，保留可读性。
    const scrim = scrimColor(baseReaderPalette.value.background)
    layers.push(`linear-gradient(${scrim}, ${scrim})`, `url("${appearanceBackgroundUrl.value}")`)

    return {
      backgroundImage: layers.join(', '),
      backgroundSize: 'cover',
      backgroundPosition: 'center',
      backgroundRepeat: 'no-repeat',
    }
  })
  const readerThemeVars = computed(() => readerPaletteCssVars(readerPalette.value))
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
    topInset: chromeTopInset.value + preferences.value.verticalInset,
    bottomInset: chromeBottomInset.value + preferences.value.verticalInset,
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
