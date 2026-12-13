import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ref, type Ref } from 'vue'

import { useWriterAppearance } from '@/features/writer/composables/useWriterAppearance'
import {
  DEFAULT_WRITER_VIEW_SETTINGS,
  type WriterViewSettings,
} from '@/features/writer/composables/useWriterViewSettings'
import {
  createDefaultWriterBackground,
  useWriterBackground,
} from '@/features/writer/services/writerBackground'
import { findWriterPalette } from '@/theme/writerPalettes'
import { hexToRgb, pickContrastingText } from '@/theme/colorMath'
import { useAppearance } from '@/theme/useAppearance'

vi.mock('@/services/ipc/invoke', () => ({
  invokeCommand: vi.fn(async () => {
    throw new Error('no backend')
  }),
}))

function makeAppearance(settings: Ref<WriterViewSettings>) {
  return useWriterAppearance(settings)
}

describe('useWriterAppearance', () => {
  beforeEach(() => {
    useWriterBackground().state.value = createDefaultWriterBackground()
  })

  it('does not override tokens while following the app appearance', () => {
    useAppearance().theme.value = 'dark'
    const settings = ref({
      ...DEFAULT_WRITER_VIEW_SETTINGS,
      // 跟随外观时这些本页值不参与，纯镜像设置 · 外观。
      paletteId: 'night' as const,
      customPaperEnabled: true,
      customPaperColor: '#101010',
      chromeColor: '#334455',
      chromeOpacity: 0.2,
    })
    const appearance = makeAppearance(settings)

    expect(appearance.active.value).toBe(false)
    expect(appearance.themeSide.value).toBe('dark')
    expect(appearance.style.value).toEqual({})
  })

  it('replays the independent palette on the writer root only', () => {
    const settings = ref({
      ...DEFAULT_WRITER_VIEW_SETTINGS,
      appearanceMode: 'independent' as const,
      paletteId: 'night',
    })
    const appearance = makeAppearance(settings)
    const night = findWriterPalette('night').colors

    expect(appearance.active.value).toBe(true)
    expect(appearance.style.value['--ripple-canvas']).toBe(night.canvas)
    expect(appearance.style.value['--ripple-text']).toBe(night.text)
    expect(appearance.style.value['--ripple-accent']).toBe(night.accent)
    expect(appearance.paperAlpha.value).toBe(1)

    const { r, g, b } = hexToRgb(night.canvas)
    expect(appearance.style.value.backgroundColor).toBe(`rgba(${r}, ${g}, ${b}, 1)`)
  })

  it('applies chrome and sidebar overrides independently', () => {
    const settings = ref({
      ...DEFAULT_WRITER_VIEW_SETTINGS,
      appearanceMode: 'independent' as const,
      chromeColor: '#112233',
      chromeOpacity: 0.75,
      sidebarColor: '#445566',
      sidebarOpacity: 0.25,
    })
    const appearance = makeAppearance(settings)

    expect(appearance.style.value['--ripple-chrome']).toContain('#112233')
    expect(appearance.style.value['--ripple-chrome']).toContain('75%')
    expect(appearance.style.value['--ripple-chrome-surface']).toContain('75%')
    expect(appearance.style.value['--ripple-chrome-sidebar']).toContain('#445566')
    expect(appearance.style.value['--ripple-chrome-sidebar']).toContain('25%')
    expect(appearance.style.value['--ripple-chrome-ink']).toBe(
      findWriterPalette('paper').colors.text,
    )
    // 正文纸面不随浮层 / 侧栏设置变透明。
    expect(appearance.style.value['--ripple-canvas']).toBe(findWriterPalette('paper').colors.canvas)
  })

  it('derives readable text from a custom paper color and lets text be overridden', () => {
    const settings = ref({
      ...DEFAULT_WRITER_VIEW_SETTINGS,
      appearanceMode: 'independent' as const,
      customPaperEnabled: true,
      customPaperColor: '#101010',
      customPaperOpacity: 0.65,
    })
    const appearance = makeAppearance(settings)

    expect(appearance.colors.value.canvas).toBe('#101010')
    expect(appearance.colors.value.text).toBe(pickContrastingText('#101010'))
    expect(appearance.paperAlpha.value).toBe(0.65)
    expect(appearance.style.value.backgroundColor).toContain('0.65')

    settings.value = { ...settings.value, customTextEnabled: true, customTextColor: '#334455' }
    expect(appearance.colors.value.text).toBe('#334455')
    expect(appearance.style.value['--ripple-text']).toBe('#334455')
  })

  it('picks the background side from the page paper when independent', () => {
    const settings = ref<WriterViewSettings>({
      ...DEFAULT_WRITER_VIEW_SETTINGS,
      appearanceMode: 'independent',
      paletteId: 'night',
    })
    const { theme } = useAppearance()
    theme.value = 'light'
    const appearance = makeAppearance(settings)

    expect(appearance.backgroundSide.value).toBe('dark')

    theme.value = 'dark'
    expect(appearance.backgroundSide.value).toBe('dark')

    settings.value = { ...settings.value, appearanceMode: 'follow' }
    expect(appearance.backgroundSide.value).toBe('dark')

    theme.value = 'light'
    expect(appearance.backgroundSide.value).toBe('light')
  })

  it('draws the local side image only when independent', () => {
    useAppearance().theme.value = 'light'
    const { state } = useWriterBackground()
    const settings = ref<WriterViewSettings>({
      ...DEFAULT_WRITER_VIEW_SETTINGS,
      appearanceMode: 'independent',
    })
    const appearance = makeAppearance(settings)

    expect(appearance.backgroundActive.value).toBe(false)
    expect(appearance.backgroundLayerStyle.value).toBeNull()

    state.value = {
      enabled: true,
      light: {
        relativePath: 'backgrounds/writer-light.png',
        opacity: 0.4,
        fill: 'tile',
        blur: 6,
      },
      dark: createDefaultWriterBackground().dark,
    }

    const style = appearance.backgroundLayerStyle.value
    expect(appearance.backgroundActive.value).toBe(true)
    expect(style?.backgroundImage).toBe('url("http://asset.localhost/backgrounds/writer-light.png")')
    expect(style?.backgroundSize).toBe('auto')
    expect(style?.backgroundRepeat).toBe('repeat')
    expect(style?.opacity).toBe('0.4')
    expect(style?.filter).toBe('blur(6px)')

    // 跟随外观时背景图由应用外壳绘制，本页不再叠一层。
    settings.value = { ...settings.value, appearanceMode: 'follow' }
    expect(appearance.backgroundActive.value).toBe(false)
    expect(appearance.backgroundLayerStyle.value).toBeNull()

    state.value = { ...state.value, enabled: false }
    settings.value = { ...settings.value, appearanceMode: 'independent' }
    expect(appearance.backgroundActive.value).toBe(false)
    expect(appearance.backgroundLayerStyle.value).toBeNull()
  })
})
