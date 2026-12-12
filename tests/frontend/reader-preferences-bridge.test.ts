import { afterEach, describe, expect, it } from 'vitest'
import { ref } from 'vue'
import type { ReaderBackground } from '@/types/app'
import { useReaderPreferencesBridge } from '@/features/reader/composables/useReaderPreferencesBridge'
import { useReaderPreferences } from '@/features/reader/services/readerPreferences'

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

  it('follows app theme and applies chrome insets', () => {
    const bridge = useReaderPreferencesBridge({
      companion: false,
      effectiveTheme: ref<'light' | 'dark'>('dark'),
      backgroundEffective: ref(background()),
      appearanceBackgroundUrl: ref(null),
    })

    expect(bridge.readerThemeSide.value).toBe('dark')
    expect(bridge.chromeTopInset.value).toBe(56)
    expect(bridge.chromeBottomInset.value).toBe(44)
    expect(bridge.readerContentStyle.value.transparentBackground).toBe(false)
    expect(bridge.backgroundActive.value).toBe(false)
  })

  it('uses explicit palette side and marks transparent background when an image exists', () => {
    const bridge = useReaderPreferencesBridge({
      companion: false,
      effectiveTheme: ref<'light' | 'dark'>('dark'),
      backgroundEffective: ref(
        background({
          enabled: true,
          light: { relativePath: 'backgrounds/a.png', opacity: 0.5, fill: 'cover', blur: 2 },
        }),
      ),
      appearanceBackgroundUrl: ref(null),
    })

    bridge.updatePreferences({ paletteMode: 'light' })

    expect(bridge.readerThemeSide.value).toBe('light')
    expect(bridge.backgroundActive.value).toBe(true)
    expect(bridge.readerContentStyle.value.transparentBackground).toBe(true)
    expect(bridge.backgroundLayerStyle.value).toBeTruthy()
  })

  it('only inherits the appearance background when enabled and no reader image is active', () => {
    const bridge = useReaderPreferencesBridge({
      companion: false,
      effectiveTheme: ref<'light' | 'dark'>('light'),
      backgroundEffective: ref(background()),
      appearanceBackgroundUrl: ref('http://asset.localhost/backgrounds/appearance.png'),
    })

    bridge.updatePreferences({ inheritAppearanceBackground: false })
    expect(bridge.backgroundActive.value).toBe(false)

    bridge.updatePreferences({ inheritAppearanceBackground: true })

    expect(bridge.backgroundActive.value).toBe(true)
    expect(bridge.readerContentStyle.value.transparentBackground).toBe(true)
    expect(bridge.backgroundLayerStyle.value?.backgroundImage).toContain(
      'http://asset.localhost/backgrounds/appearance.png',
    )
    expect(bridge.backgroundLayerStyle.value?.backgroundImage).toContain('linear-gradient')
  })

  it('keeps explicit reader palettes independent and composites a translucent custom color', () => {
    const bridge = useReaderPreferencesBridge({
      companion: false,
      effectiveTheme: ref<'light' | 'dark'>('light'),
      backgroundEffective: ref(background()),
      appearanceBackgroundUrl: ref('http://asset.localhost/backgrounds/appearance.png'),
    })

    bridge.updatePreferences({ paletteMode: 'light', customBackgroundEnabled: true })
    expect(bridge.backgroundActive.value).toBe(false)

    bridge.updatePreferences({
      paletteMode: 'follow',
      customBackgroundEnabled: true,
      customBackgroundColor: '#ffffff',
      customBackgroundOpacity: 0.5,
    })
    expect(bridge.backgroundActive.value).toBe(true)
    expect(bridge.backgroundLayerStyle.value?.backgroundImage).toContain(
      'rgba(255, 255, 255, 0.5)',
    )
    expect(bridge.backgroundLayerStyle.value?.backgroundImage).toContain('appearance.png')
  })

  it('lets the reader background image win over the inherited appearance background', () => {
    const bridge = useReaderPreferencesBridge({
      companion: false,
      effectiveTheme: ref<'light' | 'dark'>('light'),
      backgroundEffective: ref(
        background({
          enabled: true,
          light: { relativePath: 'backgrounds/reader.png', opacity: 0.4, fill: 'cover', blur: 0 },
        }),
      ),
      appearanceBackgroundUrl: ref('http://asset.localhost/backgrounds/appearance.png'),
    })

    bridge.updatePreferences({ inheritAppearanceBackground: true })

    expect(bridge.backgroundActive.value).toBe(true)
    expect(bridge.backgroundLayerStyle.value?.backgroundImage).toContain('backgrounds/reader.png')
    expect(bridge.backgroundLayerStyle.value?.backgroundImage).not.toContain('appearance.png')
  })

  it('uses companion chrome insets', () => {
    const bridge = useReaderPreferencesBridge({
      companion: true,
      effectiveTheme: ref<'light' | 'dark'>('light'),
      backgroundEffective: ref(background()),
      appearanceBackgroundUrl: ref(null),
    })

    expect(bridge.chromeTopInset.value).toBe(36)
    expect(bridge.chromeBottomInset.value).toBe(34)
  })
})
