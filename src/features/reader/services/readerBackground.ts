import { computed, ref } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import type { ReaderBackground, ReaderBackgroundSlot, ReaderBackgroundState } from '@/types/app'
import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { libraryAssetUrl } from '@/services/ipc/assets'
import { ReaderBackgroundStateSchema } from '@/services/ipc/schemas'

export type ReaderBackgroundScope = 'global' | 'book'
export type ReaderBackgroundSide = 'light' | 'dark'

export function createDefaultBackgroundSlot(): ReaderBackgroundSlot {
  return { relativePath: null, opacity: 0.25, fill: 'cover', blur: 0 }
}

export function createDefaultReaderBackground(): ReaderBackground {
  return {
    enabled: false,
    light: createDefaultBackgroundSlot(),
    dark: createDefaultBackgroundSlot(),
  }
}

const state = ref<ReaderBackgroundState>({
  global: createDefaultReaderBackground(),
  book: null,
})
const currentBookId = ref<string | null>(null)
const loadedBookId = ref<string | null | undefined>(undefined)
const busy = ref(false)
let loadPromise: Promise<void> | null = null
let loadTarget: string | null = null

async function fetchState(bookId: string | null): Promise<void> {
  const raw = await invokeCommand<unknown>(Commands.readerBackgroundGet, { bookId })
  state.value = ReaderBackgroundStateSchema.parse(raw)
  currentBookId.value = bookId
  loadedBookId.value = bookId
}

function getPair(scope: ReaderBackgroundScope): ReaderBackground | null {
  return scope === 'book' ? state.value.book : state.value.global
}

/** 阅读器背景图设置按书籍加载，阅读页与设置面板共享同一份状态。 */
export function useReaderBackground() {
  const effective = computed(() => state.value.book ?? state.value.global)

  async function load(bookId?: string | null): Promise<void> {
    const id = bookId?.trim() || null

    if (loadedBookId.value === id) return

    if (loadPromise && loadTarget === id) {
      await loadPromise
      return
    }

    loadTarget = id
    loadPromise = fetchState(id)

    try {
      await loadPromise
    } catch {
      // 背景设置读取失败不阻断阅读。
    } finally {
      loadPromise = null
      loadTarget = null
    }
  }

  function previewSlot(
    scope: ReaderBackgroundScope,
    side: ReaderBackgroundSide,
    patch: Partial<ReaderBackgroundSlot>,
  ): void {
    const pair = getPair(scope)

    if (!pair) return

    const next: ReaderBackground = { ...pair, [side]: { ...pair[side], ...patch } }

    if (scope === 'book') state.value = { ...state.value, book: next }
    else state.value = { ...state.value, global: next }
  }

  function previewPair(scope: ReaderBackgroundScope, patch: Partial<ReaderBackground>): void {
    const pair = getPair(scope)

    if (!pair) return

    const next: ReaderBackground = { ...pair, ...patch }

    if (scope === 'book') state.value = { ...state.value, book: next }
    else state.value = { ...state.value, global: next }
  }

  async function save(
    scope: ReaderBackgroundScope,
    settings: ReaderBackground,
  ): Promise<ReaderBackgroundState> {
    const bookId = scope === 'book' ? currentBookId.value : null

    if (scope === 'book' && !bookId) {
      throw new Error('缺少书籍信息')
    }

    const raw = await invokeCommand<unknown>(Commands.readerBackgroundSave, { bookId, settings })
    state.value = ReaderBackgroundStateSchema.parse(raw)
    return state.value
  }

  async function chooseImage(
    scope: ReaderBackgroundScope,
    side: ReaderBackgroundSide,
  ): Promise<ReaderBackgroundState | null> {
    const selected = await open({
      multiple: false,
      filters: [{ name: '图片', extensions: ['png', 'jpg', 'jpeg', 'webp'] }],
    })

    if (!selected || Array.isArray(selected)) return null

    busy.value = true

    try {
      const raw = await invokeCommand<unknown>(Commands.readerBackgroundSetImage, {
        input: { bookId: scope === 'book' ? currentBookId.value : null, side, path: selected },
      })
      state.value = ReaderBackgroundStateSchema.parse(raw)
      return state.value
    } finally {
      busy.value = false
    }
  }

  async function clearImage(
    scope: ReaderBackgroundScope,
    side: ReaderBackgroundSide,
  ): Promise<ReaderBackgroundState> {
    const raw = await invokeCommand<unknown>(Commands.readerBackgroundClearImage, {
      input: { bookId: scope === 'book' ? currentBookId.value : null, side },
    })
    state.value = ReaderBackgroundStateSchema.parse(raw)
    return state.value
  }

  async function reset(scope: ReaderBackgroundScope): Promise<ReaderBackgroundState> {
    const raw = await invokeCommand<unknown>(Commands.readerBackgroundReset, {
      bookId: scope === 'book' ? currentBookId.value : null,
    })
    state.value = ReaderBackgroundStateSchema.parse(raw)
    return state.value
  }

  async function customizeBook(): Promise<ReaderBackgroundState> {
    const base = state.value.global
    const pair: ReaderBackground = {
      enabled: false,
      light: { ...base.light, relativePath: null },
      dark: { ...base.dark, relativePath: null },
    }

    return save('book', pair)
  }

  return {
    state,
    currentBookId,
    busy,
    effective,
    load,
    getPair,
    previewSlot,
    previewPair,
    save,
    chooseImage,
    clearImage,
    reset,
    customizeBook,
  }
}

export function backgroundSlotUrl(slot: ReaderBackgroundSlot | null): string | null {
  return slot?.relativePath ? libraryAssetUrl(slot.relativePath) : null
}

export function backgroundSlotStyle(slot: ReaderBackgroundSlot | null) {
  if (!slot?.relativePath) return null

  const url = libraryAssetUrl(slot.relativePath)

  return {
    backgroundImage: `url("${url}")`,
    backgroundSize: slot.fill === 'tile' ? 'auto' : slot.fill,
    backgroundRepeat: slot.fill === 'tile' ? 'repeat' : 'no-repeat',
    backgroundPosition: 'center',
    opacity: String(slot.opacity),
    filter: slot.blur > 0 ? `blur(${slot.blur}px)` : undefined,
    transform: slot.blur > 0 ? 'scale(1.04)' : undefined,
  }
}
