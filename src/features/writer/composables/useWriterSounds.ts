import { ref } from 'vue'

import { forgetTypingSound } from '@/features/writer/services/feedback/typingSound'
import {
  deleteWriterSound,
  importWriterSound,
  listWriterSounds,
} from '@/features/writer/services/writerSounds'
import { libraryAssetUrl } from '@/services/ipc/assets'
import type { WriterSound } from '@/types/app'

const MAX_SOUND_SECONDS = 15
const METADATA_TIMEOUT_MS = 5_000

function readDuration(url: string): Promise<number | null> {
  if (typeof Audio === 'undefined') return Promise.resolve(null)

  return new Promise((resolve) => {
    const audio = new Audio(url)
    let settled = false
    const timer = window.setTimeout(() => finish(null), METADATA_TIMEOUT_MS)

    function finish(value: number | null) {
      if (settled) return
      settled = true
      window.clearTimeout(timer)
      audio.removeEventListener('loadedmetadata', onLoaded)
      audio.removeEventListener('error', onError)

      // 只读取元数据，结束后主动释放临时 audio，避免继续占用媒体资源。
      try {
        audio.src = ''
        audio.load()
      } catch {
        // 释放失败不影响时长判断。
      }

      resolve(value)
    }

    function onLoaded() {
      finish(Number.isFinite(audio.duration) ? audio.duration : null)
    }

    function onError() {
      finish(null)
    }

    audio.preload = 'metadata'
    audio.addEventListener('loadedmetadata', onLoaded)
    audio.addEventListener('error', onError)
  })
}

async function ensureShortSound(sound: WriterSound): Promise<void> {
  const duration = await readDuration(libraryAssetUrl(sound.relativePath))
  if (duration === null || duration <= MAX_SOUND_SECONDS) return

  await deleteWriterSound(sound.id).catch(() => undefined)
  throw new Error(`音效时长不能超过 ${MAX_SOUND_SECONDS} 秒`)
}

export function useWriterSounds() {
  const sounds = ref<WriterSound[]>([])
  const loading = ref(false)
  const importing = ref(false)
  const error = ref<string | null>(null)
  let initialized = false

  async function load(): Promise<void> {
    if (loading.value) return
    loading.value = true
    error.value = null

    try {
      sounds.value = await listWriterSounds()
      initialized = true
    } catch (cause) {
      error.value = cause instanceof Error ? cause.message : String(cause)
    } finally {
      loading.value = false
    }
  }

  async function ensureLoaded(): Promise<void> {
    if (!initialized) await load()
  }

  async function importSound(sourcePath: string, name?: string): Promise<WriterSound> {
    importing.value = true
    error.value = null

    try {
      const sound = await importWriterSound(sourcePath, name)
      await ensureShortSound(sound)
      await load()
      return sound
    } catch (cause) {
      const message = cause instanceof Error ? cause.message : String(cause)
      error.value = message
      throw new Error(message, { cause })
    } finally {
      importing.value = false
    }
  }

  async function removeSound(id: string): Promise<void> {
    error.value = null
    const removed = sounds.value.find((sound) => sound.id === id)

    try {
      await deleteWriterSound(id)
      if (removed) forgetTypingSound(libraryAssetUrl(removed.relativePath))
      await load()
    } catch (cause) {
      const message = cause instanceof Error ? cause.message : String(cause)
      error.value = message
      throw new Error(message, { cause })
    }
  }

  return {
    sounds,
    loading,
    importing,
    error,
    load,
    ensureLoaded,
    importSound,
    removeSound,
  }
}
