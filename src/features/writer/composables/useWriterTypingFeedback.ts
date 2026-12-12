import { watch, type ComputedRef, type Ref } from 'vue'

import type { EditorTypingEvent } from '@/features/writer/services/editor/editorAdapter'
import type { WriterEffectPreset } from '@/features/writer/services/feedback/presets'
import { customSoundIdOf } from '@/features/writer/services/feedback/presets'
import {
  playTypingSound,
  preloadTypingSound,
} from '@/features/writer/services/feedback/typingSound'
import { libraryAssetUrl } from '@/services/ipc/assets'
import type { WriterSound } from '@/types/app'
import type { WriterFeedbackSettings } from '@/features/writer/composables/useWriterFeedbackSettings'

export interface TypingEffectsHandle {
  spawn: (
    x: number,
    y: number,
    preset: WriterEffectPreset,
    text?: string,
  ) => void
}

const SOUND_INTERVAL_MS = 26
const EFFECT_INTERVAL_MS = 32

interface UseWriterTypingFeedbackOptions {
  settings: ComputedRef<WriterFeedbackSettings> | Ref<WriterFeedbackSettings>
  sounds: ComputedRef<WriterSound[]> | Ref<WriterSound[]>
  effects: Ref<TypingEffectsHandle | null>
}

function now(): number {
  return typeof performance !== 'undefined' ? performance.now() : Date.now()
}

export function useWriterTypingFeedback(options: UseWriterTypingFeedbackOptions) {
  let lastSoundAt = -SOUND_INTERVAL_MS
  let lastEffectAt = -EFFECT_INTERVAL_MS

  function customUrl(preset: string): string | null {
    const id = customSoundIdOf(preset)
    if (!id) return null
    const sound = options.sounds.value.find((item) => item.id === id)
    return sound ? libraryAssetUrl(sound.relativePath) : null
  }

  function playCurrentSound(): void {
    const settings = options.settings.value
    playTypingSound(
      settings.soundPreset,
      {
        volume: settings.volume,
        playbackRate: settings.playbackRate,
      },
      customUrl(settings.soundPreset),
    )
  }

  function preloadCurrentSound(): void {
    const settings = options.settings.value
    if (!settings.soundEnabled) return
    if (!settings.soundPreset.startsWith('custom:')) return
    preloadTypingSound(customUrl(settings.soundPreset))
  }

  function onTyping(event: EditorTypingEvent): void {
    if (event.source !== 'insert') return
    if (typeof document !== 'undefined' && document.visibilityState === 'hidden') return

    const settings = options.settings.value
    const timestamp = now()

    if (settings.soundEnabled && timestamp - lastSoundAt >= SOUND_INTERVAL_MS) {
      lastSoundAt = timestamp
      playCurrentSound()
    }

    if (
      settings.effectPreset !== 'none' &&
      timestamp - lastEffectAt >= EFFECT_INTERVAL_MS
    ) {
      lastEffectAt = timestamp
      options.effects.value?.spawn(
        event.clientX,
        event.clientY,
        settings.effectPreset,
        event.text,
      )
    }
  }

  function previewSound(): void {
    playCurrentSound()
  }

  function effectPreviewPoint(): { x: number; y: number } {
    if (typeof document !== 'undefined') {
      const editor = document.querySelector<HTMLElement>('.writer-editor')
      if (editor) {
        const rect = editor.getBoundingClientRect()
        if (rect.width > 0 && rect.height > 0) {
          return {
            x: rect.left + rect.width / 2,
            y: rect.top + Math.min(rect.height * 0.42, 240),
          }
        }
      }
    }
    return { x: window.innerWidth / 2, y: window.innerHeight / 2 }
  }

  function previewEffect(): void {
    const settings = options.settings.value
    if (settings.effectPreset === 'none') return

    const { x, y } = effectPreviewPoint()
    // 连播三次并轻微错位，让一次点击就能看清动效的起势与层次
    for (let index = 0; index < 3; index += 1) {
      window.setTimeout(() => {
        options.effects.value?.spawn(
          x + (index - 1) * 36,
          y,
          settings.effectPreset,
          index === 1 ? '预览' : '',
        )
      }, index * 200)
    }
  }

  watch(
    () =>
      [
        options.settings.value.soundPreset,
        options.settings.value.soundEnabled,
        options.sounds.value,
      ] as const,
    preloadCurrentSound,
    { immediate: true },
  )

  return { onTyping, previewSound, previewEffect }
}
