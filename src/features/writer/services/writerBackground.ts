import { ref } from 'vue'
import { open } from '@/platform/dialog'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { WriterBackgroundSchema } from '@/services/ipc/schemas'
import type { WriterBackground, WriterBackgroundSlot } from '@/types/app'

export type WriterBackgroundSide = 'light' | 'dark'

export function createDefaultWriterBackgroundSlot(): WriterBackgroundSlot {
  return { relativePath: null, opacity: 0.25, fill: 'cover', blur: 0 }
}

export function createDefaultWriterBackground(): WriterBackground {
  return {
    enabled: false,
    light: createDefaultWriterBackgroundSlot(),
    dark: createDefaultWriterBackgroundSlot(),
  }
}

const state = ref<WriterBackground>(createDefaultWriterBackground())
const busy = ref(false)
let loaded = false
let loadPromise: Promise<void> | null = null

async function fetchState(): Promise<void> {
  const raw = await invokeCommand<unknown>(Commands.writerBackgroundGet)
  state.value = WriterBackgroundSchema.parse(raw)
  loaded = true
}

/** 码字台背景图设置是应用级单例，写作页与设置面板共享同一份状态。 */
export function useWriterBackground() {
  async function load(): Promise<void> {
    if (loaded) return
    if (loadPromise) {
      await loadPromise
      return
    }

    loadPromise = fetchState()

    try {
      await loadPromise
    } catch {
      // 背景设置读取失败不阻断码字。
    } finally {
      loadPromise = null
    }
  }

  function preview(side: WriterBackgroundSide, patch: Partial<WriterBackgroundSlot>): void {
    state.value = {
      ...state.value,
      [side]: { ...state.value[side], ...patch },
    }
  }

  function previewPair(patch: Partial<WriterBackground>): void {
    state.value = { ...state.value, ...patch }
  }

  async function save(): Promise<WriterBackground> {
    const raw = await invokeCommand<unknown>(Commands.writerBackgroundSave, {
      settings: state.value,
    })
    state.value = WriterBackgroundSchema.parse(raw)
    return state.value
  }

  async function chooseImage(side: WriterBackgroundSide): Promise<WriterBackground | null> {
    const selected = await open({
      multiple: false,
      filters: [{ name: '图片', extensions: ['png', 'jpg', 'jpeg', 'webp'] }],
    })

    if (!selected || Array.isArray(selected)) return null

    busy.value = true

    try {
      const raw = await invokeCommand<unknown>(Commands.writerBackgroundSetImage, {
        input: { side, path: selected },
      })
      state.value = WriterBackgroundSchema.parse(raw)
      return state.value
    } finally {
      busy.value = false
    }
  }

  async function clearImage(side: WriterBackgroundSide): Promise<WriterBackground> {
    const raw = await invokeCommand<unknown>(Commands.writerBackgroundClearImage, {
      input: { side },
    })
    state.value = WriterBackgroundSchema.parse(raw)
    return state.value
  }

  async function reset(): Promise<WriterBackground> {
    const raw = await invokeCommand<unknown>(Commands.writerBackgroundReset)
    state.value = WriterBackgroundSchema.parse(raw)
    return state.value
  }

  return { state, busy, load, preview, previewPair, save, chooseImage, clearImage, reset }
}

export { backgroundSlotStyle as writerBackgroundSlotStyle } from '@/theme/backgroundLayer'
