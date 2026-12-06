import { computed, ref } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import type { ReaderBackground } from '@/types/app'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { libraryAssetUrl } from '@/services/ipc/assets'
import { ReaderBackgroundSchema } from '@/services/ipc/schemas'

export const defaultReaderBackground: ReaderBackground = {
  enabled: false,
  relativePath: null,
  opacity: 0.25,
  fill: 'cover',
  blur: 0,
}

const background = ref<ReaderBackground>({ ...defaultReaderBackground })
const loaded = ref(false)
const busy = ref(false)
let loadPromise: Promise<void> | null = null

async function fetchBackground(): Promise<void> {
  const raw = await invokeCommand<unknown>(Commands.readerBackgroundGet)
  background.value = ReaderBackgroundSchema.parse(raw)
  loaded.value = true
}

/** 阅读器背景图设置是应用级单例，阅读页与设置面板共享同一份状态。 */
export function useReaderBackground() {
  const imageUrl = computed(() =>
    background.value.relativePath ? libraryAssetUrl(background.value.relativePath) : null,
  )
  const active = computed(() => background.value.enabled && Boolean(background.value.relativePath))

  const layerStyle = computed(() => {
    if (!active.value || !imageUrl.value) return null

    const { fill, blur, opacity } = background.value

    return {
      backgroundImage: `url("${imageUrl.value}")`,
      backgroundSize: fill === 'tile' ? 'auto' : fill,
      backgroundRepeat: fill === 'tile' ? 'repeat' : 'no-repeat',
      backgroundPosition: 'center',
      opacity: String(opacity),
      filter: blur > 0 ? `blur(${blur}px)` : undefined,
      transform: blur > 0 ? 'scale(1.04)' : undefined,
    }
  })

  async function load(): Promise<void> {
    if (loaded.value) return
    if (!loadPromise) {
      loadPromise = fetchBackground().finally(() => {
        loadPromise = null
      })
    }

    try {
      await loadPromise
    } catch {
      // 背景设置读取失败不阻断阅读。
    }
  }

  async function save(
    patch: Partial<Pick<ReaderBackground, 'enabled' | 'opacity' | 'fill' | 'blur'>>,
  ): Promise<ReaderBackground> {
    const next = { ...background.value, ...patch }
    const raw = await invokeCommand<unknown>(Commands.readerBackgroundSave, {
      settings: {
        enabled: next.enabled,
        opacity: next.opacity,
        fill: next.fill,
        blur: next.blur,
      },
    })
    background.value = ReaderBackgroundSchema.parse(raw)
    loaded.value = true
    return background.value
  }

  async function chooseImage(): Promise<ReaderBackground | null> {
    const selected = await open({
      multiple: false,
      filters: [{ name: '图片', extensions: ['png', 'jpg', 'jpeg', 'webp'] }],
    })

    if (!selected || Array.isArray(selected)) return null

    busy.value = true

    try {
      const raw = await invokeCommand<unknown>(Commands.readerBackgroundSetImage, {
        input: { path: selected },
      })
      background.value = ReaderBackgroundSchema.parse(raw)
      loaded.value = true
      return background.value
    } finally {
      busy.value = false
    }
  }

  async function clear(): Promise<ReaderBackground> {
    const raw = await invokeCommand<unknown>(Commands.readerBackgroundClear)
    background.value = ReaderBackgroundSchema.parse(raw)
    loaded.value = true
    return background.value
  }

  return {
    background,
    busy,
    imageUrl,
    active,
    layerStyle,
    load,
    save,
    chooseImage,
    clear,
  }
}
