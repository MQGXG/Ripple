import { computed, ref, watchEffect } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { getSetting, setSetting, SettingsKeys } from '@/services/settings'
import { findSkin, skins, type Skin } from './skins'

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

if (stored.skin && skins.some((skin) => skin.id === stored.skin)) {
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
const currentSkin = computed<Skin>(() => findSkin(skinId.value))

const backgroundStyle = computed(() => {
  const skin = currentSkin.value

  if (!skin.image) return {}

  const overlay =
    effectiveTheme.value === 'dark' ? 'rgba(10, 12, 14, 0.38)' : 'rgba(247, 244, 236, 0.18)'

  return {
    backgroundImage: `linear-gradient(${overlay}, ${overlay}), url("${skin.image}")`,
    backgroundSize: 'cover',
    backgroundPosition: 'center',
    backgroundAttachment: 'fixed',
  }
})

const sidebarStyle = computed(() =>
  currentSkin.value.image
    ? { backgroundColor: 'color-mix(in srgb, var(--ripple-sidebar) 74%, transparent)' }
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
  if (skins.some((skin) => skin.id === id)) {
    skinId.value = id
  }
}

function resetAppearance() {
  theme.value = 'light'
  skinId.value = 'default'
}

export function useAppearance() {
  return {
    theme,
    skinId,
    effectiveTheme,
    currentSkin,
    skins,
    backgroundStyle,
    sidebarStyle,
    setTheme,
    setSkin,
    resetAppearance,
  }
}
