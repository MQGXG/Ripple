import { computed, ref } from 'vue'
import { open } from '@/platform/dialog'
import { libraryAssetUrl } from '@/services/ipc/assets'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { AppearanceBackgroundSchema } from '@/services/ipc/schemas'
import { getSetting } from '@/services/settings'
import type { AppearanceBackground } from '@/types/app'

/** 后端托管的整体背景图设置；图片文件位于资料库 `backgrounds/`。 */
export const APPEARANCE_BACKGROUND_SETTINGS_KEY = 'ui.appearance.background'

function readStoredBackground(): AppearanceBackground {
  try {
    const raw = getSetting(APPEARANCE_BACKGROUND_SETTINGS_KEY)
    const parsed = raw ? (JSON.parse(raw) as unknown) : null

    if (!parsed || typeof parsed !== 'object') return { relativePath: null }

    const relativePath = (parsed as Record<string, unknown>).relativePath

    return {
      relativePath:
        typeof relativePath === 'string' && relativePath.trim() ? relativePath : null,
    }
  } catch {
    return { relativePath: null }
  }
}

export const customBackgroundPath = ref<string | null>(readStoredBackground().relativePath)

export const customBackgroundUrl = computed(() =>
  customBackgroundPath.value ? libraryAssetUrl(customBackgroundPath.value) : null,
)

export async function chooseCustomBackground(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    title: '选择应用背景图',
    filters: [{ name: '图片', extensions: ['png', 'jpg', 'jpeg', 'webp'] }],
  })

  if (!selected || Array.isArray(selected)) return null

  const raw = await invokeCommand<unknown>(Commands.appearanceBackgroundSetImage, {
    path: selected,
  })
  const background = AppearanceBackgroundSchema.parse(raw)
  customBackgroundPath.value = background.relativePath

  return background.relativePath
}

export async function clearCustomBackground(): Promise<void> {
  const raw = await invokeCommand<unknown>(Commands.appearanceBackgroundClearImage)
  AppearanceBackgroundSchema.parse(raw)
  customBackgroundPath.value = null
}
