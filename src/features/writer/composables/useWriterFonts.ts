import { ref } from 'vue'

import { importedFontFamily } from '@/features/writer/composables/useWriterTypography'
import {
  deleteWriterFont,
  importWriterFont,
  listWriterFonts,
} from '@/features/writer/services/writerFonts'
import { libraryAssetUrl } from '@/services/ipc/assets'
import type { WriterFont } from '@/types/app'

const loadedFaces = new Map<string, FontFace>()
const loadingFaces = new Map<string, Promise<void>>()

function loadFontFace(font: WriterFont): Promise<void> {
  const family = importedFontFamily(font.id)
  if (loadedFaces.has(family)) return Promise.resolve()

  const pending = loadingFaces.get(family)
  if (pending) return pending

  const url = libraryAssetUrl(font.relativePath)
  const face = new FontFace(family, `url("${url}")`)

  const promise = face
    .load()
    .then((loaded) => {
      document.fonts.add(loaded)
      loadedFaces.set(family, loaded)
    })
    .catch(() => {
      throw new Error(`字体「${font.name}」加载失败，请重新导入`)
    })
    .finally(() => {
      loadingFaces.delete(family)
    })

  loadingFaces.set(family, promise)
  return promise
}

export function useWriterFonts() {
  const fonts = ref<WriterFont[]>([])
  const loading = ref(false)
  const error = ref<string | null>(null)
  let initialized = false

  async function load(): Promise<void> {
    if (loading.value) return
    loading.value = true
    error.value = null

    try {
      fonts.value = await listWriterFonts()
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

  async function importFont(sourcePath: string, name?: string): Promise<WriterFont> {
    error.value = null

    try {
      const font = await importWriterFont(sourcePath, name)
      await load()
      return font
    } catch (cause) {
      const message = cause instanceof Error ? cause.message : String(cause)
      error.value = message
      throw new Error(message, { cause })
    }
  }

  async function removeFont(id: string): Promise<void> {
    error.value = null

    try {
      await deleteWriterFont(id)
      const family = importedFontFamily(id)
      const face = loadedFaces.get(family)
      if (face) {
        document.fonts.delete(face)
        loadedFaces.delete(family)
      }
      await load()
    } catch (cause) {
      const message = cause instanceof Error ? cause.message : String(cause)
      error.value = message
      throw new Error(message, { cause })
    }
  }

  async function ensureFontLoaded(fontId: string): Promise<void> {
    const font = fonts.value.find((item) => item.id === fontId)
    if (!font) return
    await loadFontFace(font)
  }

  return { fonts, loading, error, load, ensureLoaded, importFont, removeFont, ensureFontLoaded }
}
