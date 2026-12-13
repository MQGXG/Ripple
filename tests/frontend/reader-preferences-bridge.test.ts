import { afterEach, describe, expect, it } from 'vitest'
import { ref } from 'vue'
import type { ReaderBackground } from '@/types/app'
import { useReaderPreferencesBridge } from '@/features/reader/composables/useReaderPreferencesBridge'
import { useReaderPreferences } from '@/features/reader/services/readerPreferences'
import { resolveAppReaderPalette } from '@/theme/appPalette'
import { resolveReaderPalette } from '@/theme/readerPalettes'

function background(overrides: Partial<ReaderBackground> = {}): ReaderBackground {
  return {
    enabled: false,
    light: { relativePath: null, opacity: 1, fill: 'cover', blur: 0 },
    dark: { relativePath: null, opacity: 1, fill: 'cover', blur: 0 },
    ...overrides,
  }
}

describe('useReaderPreferencesBridge', () => {
  afterEach(() => {
    useReaderPreferences().resetPreferences()
  })

  it('follows the app theme, app palette and chrome insets', () => {
    const bridge = useReaderPreferencesBridge({
      companion: false,
      effectiveTheme: ref<'light' | 'dark'>('dark'),
      backgroundEffective: ref(background()),
      appearanceScrim: ref(0.52),
      appearanceBackgroundUrl: ref(null),
    })

    expect(bridge.followAppearance.value).toBe(true)
    expect(bridge.readerThemeSide.value).toBe('dark')
    expect(bridge.readerPalette.value.background).toBe(resolveAppReaderPalette('dark').background)
    expect(bridge.readerPalette.value.text).toBe(resolveAppReaderPalette('dark').text)
    // 跟随外观时不注入本页 token，颜色全部继承应用外观。
    expect(bridge.readerThemeVars.value['--ripple-text']).toBeUndefined()
    expect(bridge.readerThemeVars.value['--ripple-chrome']).toBeUndefined()
    expect(bridge.readerThemeVars.value.backgroundColor).toBe(
      resolveAppReaderPalette('dark').background,
    )
    expect(bridge.chromeTopInset.value).toBe(56)
    expect(bridge.chromeBottomInset.value).toBe(44)
    expect(bridge.readerContentStyle.value.transparentBackground).toBe(false)
    expect(bridge.backgroundActive.value).toBe(false)
  })

  it('uses the independent palette side and the reader background image', () => {
    const bridge = useReaderPreferencesBridge({
      companion: false,
      effectiveTheme: ref<'light' | 'dark'>('dark'),
      backgroundEffective: ref(
        background({
          enabled: true,
          light: { relativePath: 'backgrounds/a.png', opacity: 0.5, fill: 'cover', blur: 2 },
        }),
      ),
      appearanceScrim: ref(0.52),
      appearanceBackgroundUrl: ref(null),
    })

    bridge.updatePreferences({ appearanceMode: 'independent', appearanceSide: 'light' })

    expect(bridge.followAppearance.value).toBe(false)
    expect(bridge.readerThemeSide.value).toBe('light')
    expect(bridge.readerPalette.value.background).toBe(
      resolveReaderPalette('paper', 'light').background,
    )
    expect(bridge.readerThemeVars.value['--ripple-text']).toBe(
      resolveReaderPalette('paper', 'light').text,
    )
    expect(bridge.backgroundActive.value).toBe(true)
    expect(bridge.readerContentStyle.value.transparentBackground).toBe(true)
    expect(bridge.backgroundLayerStyle.value?.backgroundImage).toContain('backgrounds/a.png')
  })

  it('uses the appearance background only while following the app', () => {
    const bridge = useReaderPreferencesBridge({
      companion: false,
      effectiveTheme: ref<'light' | 'dark'>('light'),
      backgroundEffective: ref(background()),
      appearanceScrim: ref(0.52),
      appearanceBackgroundUrl: ref('http://asset.localhost/backgrounds/appearance.png'),
    })

    expect(bridge.backgroundActive.value).toBe(true)
    expect(bridge.readerContentStyle.value.transparentBackground).toBe(true)
    expect(bridge.backgroundLayerStyle.value?.backgroundImage).toContain(
      'http://asset.localhost/backgrounds/appearance.png',
    )
    expect(bridge.backgroundLayerStyle.value?.backgroundImage).toContain('linear-gradient')

    bridge.updatePreferences({ appearanceMode: 'independent' })

    // 独立后完全不受设置 · 外观的背景图影响。
    expect(bridge.backgroundActive.value).toBe(false)
    expect(bridge.backgroundLayerStyle.value).toBeNull()
  })

  it('ignores local custom colors in follow mode and applies them when independent', () => {
    const bridge = useReaderPreferencesBridge({
      companion: false,
      effectiveTheme: ref<'light' | 'dark'>('light'),
      backgroundEffective: ref(background()),
      appearanceScrim: ref(0.52),
      appearanceBackgroundUrl: ref(null),
    })

    bridge.updatePreferences({
      customTextEnabled: true,
      customTextColor: '#334455',
      customBackgroundEnabled: true,
      customBackgroundColor: '#ffffff',
    })

    expect(bridge.readerPalette.value.text).toBe(resolveAppReaderPalette('light').text)

    bridge.updatePreferences({ appearanceMode: 'independent' })

    expect(bridge.readerPalette.value.text).toBe('#334455')
    expect(bridge.readerThemeVars.value['--ripple-text']).toBe('#334455')
    expect(bridge.readerPalette.value.background).not.toBe(
      resolveAppReaderPalette('light').background,
    )
  })

  it('passes chrome and sidebar settings into independent tokens', () => {
    const bridge = useReaderPreferencesBridge({
      companion: false,
      effectiveTheme: ref<'light' | 'dark'>('light'),
      backgroundEffective: ref(background()),
      appearanceScrim: ref(0.52),
      appearanceBackgroundUrl: ref(null),
    })

    bridge.updatePreferences({
      appearanceMode: 'independent',
      chromeColor: '#112233',
      chromeOpacity: 0.7,
      sidebarColor: '#445566',
      sidebarOpacity: 0.3,
    })

    expect(bridge.readerThemeVars.value['--ripple-chrome']).toContain('#112233')
    expect(bridge.readerThemeVars.value['--ripple-chrome']).toContain('70%')
    expect(bridge.readerThemeVars.value['--ripple-chrome-sidebar']).toContain('#445566')
    expect(bridge.readerThemeVars.value['--ripple-chrome-sidebar']).toContain('30%')
    // 正文纸面不随浮层 / 侧栏变透明。
    expect(bridge.readerThemeVars.value['--ripple-canvas']).toBe(
      resolveReaderPalette('paper', 'light').background,
    )
  })

  it('follows the app background strength for the reader scrim', () => {
    const appearanceScrim = ref(0.2)
    const bridge = useReaderPreferencesBridge({
      companion: false,
      effectiveTheme: ref<'light' | 'dark'>('light'),
      backgroundEffective: ref(background()),
      appearanceScrim,
      appearanceBackgroundUrl: ref('http://asset.localhost/backgrounds/appearance.png'),
    })

    // 跟随外观时遮罩与设置页「背景浓度」同源，不再叠加额外下限。
    expect(bridge.backgroundLayerStyle.value?.backgroundImage).toContain(
      'rgba(247, 244, 236, 0.2)',
    )

    appearanceScrim.value = 0.9
    expect(bridge.backgroundLayerStyle.value?.backgroundImage).toContain(
      'rgba(247, 244, 236, 0.9)',
    )
  })

  it('uses companion chrome insets', () => {
    const bridge = useReaderPreferencesBridge({
      companion: true,
      effectiveTheme: ref<'light' | 'dark'>('light'),
      backgroundEffective: ref(background()),
      appearanceScrim: ref(0.52),
      appearanceBackgroundUrl: ref(null),
    })

    expect(bridge.chromeTopInset.value).toBe(36)
    expect(bridge.chromeBottomInset.value).toBe(34)
  })
})
