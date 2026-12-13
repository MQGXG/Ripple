import { beforeEach, describe, expect, it, vi } from 'vitest'
import { nextTick, type Ref } from 'vue'

const state = vi.hoisted(() => ({
  getSetting: vi.fn<() => string | null>(),
  setSetting: vi.fn(),
  customPath: null as Ref<string | null> | null,
  customUrl: null as Ref<string | null> | null,
}))

vi.mock('@/services/settings', () => ({
  getSetting: state.getSetting,
  setSetting: state.setSetting,
  SettingsKeys: { appearance: 'ui.appearance' },
}))

vi.mock('@/platform/window', () => ({
  getCurrentWindow: () => ({ setTheme: async () => {} }),
}))

vi.mock('@/theme/skins', () => ({
  CUSTOM_SKIN_ID: 'custom',
  skins: [
    { id: 'default', name: '宣纸', description: '默认暖白纸面。' },
    { id: 'ink-wash', name: '水墨云烟', description: '远山与静水。', image: 'ink-wash.svg' },
  ],
  findSkin: (id: string) =>
    id === 'ink-wash'
      ? { id: 'ink-wash', name: '水墨云烟', description: '远山与静水。', image: 'ink-wash.svg' }
      : { id: 'default', name: '宣纸', description: '默认暖白纸面。' },
}))

vi.mock('@/theme/appearanceBackground', async () => {
  const { ref } = await import('vue')
  // 跨 resetModules 复用同一个 ref，测试才能在外层先设置托管路径再加载外观模块。
  const path = state.customPath ?? ref<string | null>(null)
  const url = state.customUrl ?? ref<string | null>(null)
  state.customPath = path
  state.customUrl = url

  return {
    customBackgroundPath: path,
    customBackgroundUrl: url,
    chooseCustomBackground: async () => null,
    clearCustomBackground: async () => {},
  }
})

async function loadAppearance(setup?: () => void) {
  vi.resetModules()
  await import('@/theme/appearanceBackground')
  setup?.()
  const module = await import('@/theme/useAppearance')
  await nextTick()

  return module
}

function stored(raw: string | null): void {
  state.getSetting.mockReturnValue(raw)
}

function lastWritten(): Record<string, unknown> {
  const call = state.setSetting.mock.calls.at(-1)

  return call ? (JSON.parse(call[1] as string) as Record<string, unknown>) : {}
}

describe('外观背景浓度', () => {
  beforeEach(() => {
    state.getSetting.mockReset()
    state.setSetting.mockReset()
    state.getSetting.mockReturnValue(null)
    if (state.customPath) state.customPath.value = null
    if (state.customUrl) state.customUrl.value = null
    delete (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__
  })

  it('归一化到滑块范围与步长', async () => {
    const { normalizeBackgroundStrength, BACKGROUND_STRENGTH_RANGE } = await loadAppearance()

    expect(normalizeBackgroundStrength(undefined)).toBe(50)
    expect(normalizeBackgroundStrength('bad')).toBe(50)
    expect(normalizeBackgroundStrength(2)).toBe(BACKGROUND_STRENGTH_RANGE.min)
    expect(normalizeBackgroundStrength(99)).toBe(BACKGROUND_STRENGTH_RANGE.max)
    expect(normalizeBackgroundStrength(47)).toBe(45)
  })

  it('预设皮肤的遮罩走语义变量，不再写死 rgba', async () => {
    stored(JSON.stringify({ theme: 'light', skin: 'ink-wash' }))

    const { useAppearance } = await loadAppearance()
    const appearance = useAppearance()
    const image = appearance.backgroundStyle.value.backgroundImage as string

    expect(image).toContain('color-mix(in srgb, var(--ripple-canvas) var(--appearance-scrim)')
    expect(image).toContain('ink-wash.svg')
    expect(image).not.toContain('rgba(')
    expect(appearance.appearanceScrim.value).toBe(0.18)
    expect(appearance.appearanceSummary.value).toContain('浅色 · 水墨云烟')
    expect(document.documentElement.style.getPropertyValue('--appearance-scrim')).toBe('18%')
    expect(lastWritten()).toMatchObject({ theme: 'light', skin: 'ink-wash', backgroundStrength: 50 })
  })

  it('自定义背景的浓度可调并写回同一个 ui.appearance 键', async () => {
    stored(JSON.stringify({ theme: 'light', skin: 'custom', backgroundStrength: 70 }))
    const { useAppearance } = await loadAppearance(() => {
      if (state.customPath) state.customPath.value = 'backgrounds/appearance.png'
      if (state.customUrl) {
        state.customUrl.value = 'http://asset.localhost/backgrounds/appearance.png'
      }
    })

    const appearance = useAppearance()

    expect(appearance.backgroundStrength.value).toBe(70)
    expect(appearance.appearanceScrim.value).toBeCloseTo(0.3)
    expect(appearance.backgroundStyle.value.backgroundImage).toContain('appearance.png')

    appearance.setBackgroundStrength(85)
    await nextTick()

    expect(appearance.appearanceScrim.value).toBeCloseTo(0.15)
    expect(appearance.appearanceSummary.value).toContain('浓度 85%')
    expect(document.documentElement.style.getPropertyValue('--appearance-scrim')).toBe('15%')
    expect(lastWritten()).toMatchObject({ skin: 'custom', backgroundStrength: 85 })
    expect(state.setSetting.mock.calls.every((call) => call[0] === 'ui.appearance')).toBe(true)
  })

  it('恢复默认会同时复位浓度', async () => {
    stored(JSON.stringify({ theme: 'dark', skin: 'ink-wash', backgroundStrength: 85 }))

    const { useAppearance } = await loadAppearance()
    const appearance = useAppearance()

    await appearance.resetAppearance()
    await nextTick()

    expect(appearance.backgroundStrength.value).toBe(50)
    expect(appearance.appearanceScrim.value).toBe(0.18)
    expect(lastWritten()).toMatchObject({ theme: 'light', skin: 'default', backgroundStrength: 50 })
  })
})
