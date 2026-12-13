import { computed, ref, watchEffect } from 'vue'
import { getCurrentWindow } from '@/platform/window'
import { getSetting, setSetting, SettingsKeys } from '@/services/settings'
import {
  chooseCustomBackground as chooseBackgroundImage,
  clearCustomBackground as clearBackgroundImage,
  customBackgroundPath,
  customBackgroundUrl,
} from './appearanceBackground'
import { CUSTOM_SKIN_ID, findSkin, skins as presetSkins, type Skin } from './skins'

export type ThemeMode = 'light' | 'dark' | 'auto'

interface StoredAppearance {
  theme?: ThemeMode
  skin?: string
  /** 自定义背景图的可见浓度（%），越大遮罩越薄。 */
  backgroundStrength?: number
}

const STORAGE_KEY = SettingsKeys.appearance

/** 背景浓度滑块范围；预设皮肤沿用固定纸纹浓度，不受此值影响。 */
export const BACKGROUND_STRENGTH_RANGE = { min: 10, max: 90, step: 5 } as const
export const DEFAULT_BACKGROUND_STRENGTH = 50
const PRESET_SKIN_SCRIM = { light: 0.18, dark: 0.38 } as const

export function normalizeBackgroundStrength(value: unknown): number {
  if (typeof value !== 'number' || !Number.isFinite(value)) return DEFAULT_BACKGROUND_STRENGTH

  return Math.min(
    BACKGROUND_STRENGTH_RANGE.max,
    Math.max(
      BACKGROUND_STRENGTH_RANGE.min,
      Math.round(value / BACKGROUND_STRENGTH_RANGE.step) * BACKGROUND_STRENGTH_RANGE.step,
    ),
  )
}

const theme = ref<ThemeMode>('light')
const skinId = ref('default')
const systemDark = ref(false)
const backgroundStrength = ref(DEFAULT_BACKGROUND_STRENGTH)

function loadStored(): StoredAppearance {
  try {
    const raw = getSetting(STORAGE_KEY)
    return raw ? (JSON.parse(raw) as StoredAppearance) : {}
  } catch {
    return {}
  }
}

const stored = loadStored()

if (stored.theme === 'light' || stored.theme === 'dark' || stored.theme === 'auto') {
  theme.value = stored.theme
}

if (stored.skin === CUSTOM_SKIN_ID) {
  if (customBackgroundPath.value) skinId.value = CUSTOM_SKIN_ID
} else if (stored.skin && presetSkins.some((skin) => skin.id === stored.skin)) {
  skinId.value = stored.skin
}

backgroundStrength.value = normalizeBackgroundStrength(stored.backgroundStrength)

if (typeof window !== 'undefined' && window.matchMedia) {
  const media = window.matchMedia('(prefers-color-scheme: dark)')
  systemDark.value = media.matches
  media.addEventListener('change', (event) => {
    systemDark.value = event.matches
  })
}

const effectiveTheme = computed<'light' | 'dark'>(() =>
  theme.value === 'auto' ? (systemDark.value ? 'dark' : 'light') : theme.value,
)

const customSkin = computed<Skin>(() => ({
  id: CUSTOM_SKIN_ID,
  name: '自定义',
  description: customBackgroundUrl.value
    ? '使用本地图片作为整个应用背景。'
    : '选择一张本地图片作为背景。',
  image: customBackgroundUrl.value ?? undefined,
}))

const skinOptions = computed<Skin[]>(() => [...presetSkins, customSkin.value])

const currentSkin = computed<Skin>(() =>
  skinId.value === CUSTOM_SKIN_ID ? customSkin.value : findSkin(skinId.value),
)

/** 背景图遮罩不透明度：自定义背景由「背景浓度」决定，预设皮肤保持原有纸纹浓度。 */
const appearanceScrim = computed(() =>
  currentSkin.value.id === CUSTOM_SKIN_ID
    ? 1 - backgroundStrength.value / 100
    : PRESET_SKIN_SCRIM[effectiveTheme.value],
)

/** 写作设置里显示的跟随状态，让用户知道「跟随」跟的是哪一套外观。 */
const appearanceSummary = computed(() => {
  const themeLabel =
    theme.value === 'auto'
      ? `跟随系统（${effectiveTheme.value === 'dark' ? '深色' : '浅色'}）`
      : effectiveTheme.value === 'dark'
        ? '深色'
        : '浅色'
  const skinLabel =
    currentSkin.value.id === CUSTOM_SKIN_ID
      ? `自定义背景 · 浓度 ${backgroundStrength.value}%`
      : currentSkin.value.name

  return `${themeLabel} · ${skinLabel}`
})

const backgroundStyle = computed(() => {
  const skin = currentSkin.value

  if (!skin.image) return {}

  // 遮罩颜色取自语义 token，强度取自 --appearance-scrim，不再写死 rgba。
  const overlay = 'color-mix(in srgb, var(--ripple-canvas) var(--appearance-scrim), transparent)'

  return {
    backgroundImage: `linear-gradient(${overlay}, ${overlay}), url("${skin.image}")`,
    backgroundSize: 'cover',
    backgroundPosition: 'center',
    backgroundAttachment: 'fixed',
  }
})

const sidebarStyle = computed(() =>
  currentSkin.value.image
    ? { backgroundColor: 'color-mix(in srgb, var(--ripple-sidebar) 50%, transparent)' }
    : {},
)

watchEffect(() => {
  if (typeof document === 'undefined') return

  const root = document.documentElement
  root.dataset.theme = effectiveTheme.value
  root.dataset.skin = currentSkin.value.id
  root.style.setProperty('--appearance-scrim', `${Math.round(appearanceScrim.value * 100)}%`)

  if (typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window) {
    void getCurrentWindow()
      .setTheme(effectiveTheme.value)
      .catch(() => {
        // 标题栏主题同步失败不影响页面主题。
      })
  }

  try {
    setSetting(
      STORAGE_KEY,
      JSON.stringify({
        theme: theme.value,
        skin: skinId.value,
        backgroundStrength: backgroundStrength.value,
      }),
    )
  } catch {
    // 主题偏好写入失败不阻断界面。
  }
})

function setTheme(value: ThemeMode) {
  theme.value = value
}

function setBackgroundStrength(value: number) {
  backgroundStrength.value = normalizeBackgroundStrength(value)
}

function setSkin(id: string) {
  if (id === CUSTOM_SKIN_ID) {
    if (customBackgroundPath.value) {
      skinId.value = CUSTOM_SKIN_ID
    }
    return
  }

  if (presetSkins.some((skin) => skin.id === id)) {
    skinId.value = id
  }
}

async function chooseCustomBackground(): Promise<void> {
  const path = await chooseBackgroundImage()

  if (path) {
    skinId.value = CUSTOM_SKIN_ID
  }
}

async function clearCustomBackground(): Promise<void> {
  if (skinId.value === CUSTOM_SKIN_ID) {
    skinId.value = 'default'
  }

  await clearBackgroundImage()
}

async function resetAppearance(): Promise<void> {
  theme.value = 'light'
  skinId.value = 'default'
  backgroundStrength.value = DEFAULT_BACKGROUND_STRENGTH

  if (customBackgroundPath.value) {
    await clearBackgroundImage()
  }
}

export function useAppearance() {
  return {
    theme,
    skinId,
    effectiveTheme,
    currentSkin,
    skins: skinOptions,
    backgroundStrength,
    appearanceScrim,
    appearanceSummary,
    backgroundStyle,
    sidebarStyle,
    customBackgroundPath,
    customBackgroundUrl,
    setTheme,
    setSkin,
    setBackgroundStrength,
    chooseCustomBackground,
    clearCustomBackground,
    resetAppearance,
  }
}
