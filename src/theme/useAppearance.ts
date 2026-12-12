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
}

const STORAGE_KEY = SettingsKeys.appearance

const theme = ref<ThemeMode>('light')
const skinId = ref('default')
const systemDark = ref(false)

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

const backgroundStyle = computed(() => {
  const skin = currentSkin.value

  if (!skin.image) return {}

  const isCustom = skin.id === CUSTOM_SKIN_ID
  const overlay = isCustom
    ? effectiveTheme.value === 'dark'
      ? 'rgba(10, 12, 14, 0.6)'
      : 'rgba(247, 244, 236, 0.52)'
    : effectiveTheme.value === 'dark'
      ? 'rgba(10, 12, 14, 0.38)'
      : 'rgba(247, 244, 236, 0.18)'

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

  if (typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window) {
    void getCurrentWindow()
      .setTheme(effectiveTheme.value)
      .catch(() => {
        // 标题栏主题同步失败不影响页面主题。
      })
  }

  try {
    setSetting(STORAGE_KEY, JSON.stringify({ theme: theme.value, skin: skinId.value }))
  } catch {
    // 主题偏好写入失败不阻断界面。
  }
})

function setTheme(value: ThemeMode) {
  theme.value = value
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
    backgroundStyle,
    sidebarStyle,
    customBackgroundPath,
    customBackgroundUrl,
    setTheme,
    setSkin,
    chooseCustomBackground,
    clearCustomBackground,
    resetAppearance,
  }
}
