import { computed, onMounted, ref, watch } from 'vue'

import { useWriterFeedbackSettings } from '@/features/writer/composables/useWriterFeedbackSettings'
import { useWriterSounds } from '@/features/writer/composables/useWriterSounds'
import {
  useWriterTypingFeedback,
  type TypingEffectsHandle,
} from '@/features/writer/composables/useWriterTypingFeedback'
import {
  customSoundIdOf,
  customSoundPresetId,
} from '@/features/writer/services/feedback/presets'
import type { WriterFeedbackSettings } from '@/features/writer/composables/useWriterFeedbackSettings'

export function useWriterFeedbackController() {
  const settings = useWriterFeedbackSettings()
  const sounds = useWriterSounds()
  const effects = ref<TypingEffectsHandle | null>(null)
  const typing = useWriterTypingFeedback({
    settings: settings.settings,
    sounds: sounds.sounds,
    effects,
  })

  onMounted(() => {
    void sounds.load()
  })

  watch(
    () => [sounds.loading.value, sounds.error.value, sounds.sounds.value] as const,
    ([loading, error, list]) => {
      if (loading || error) return
      const id = customSoundIdOf(settings.settings.value.soundPreset)
      if (id && !list.some((sound) => sound.id === id)) {
        patch({ soundPreset: 'piano' })
      }
    },
  )

  function setEffects(value: unknown) {
    effects.value = (value as TypingEffectsHandle | null) ?? null
  }

  function update(next: WriterFeedbackSettings) {
    settings.update(next)
  }

  function patch(partial: Partial<WriterFeedbackSettings>) {
    settings.patch(partial)
  }

  async function importSound(path: string) {
    try {
      const sound = await sounds.importSound(path)
      patch({
        soundEnabled: true,
        soundPreset: customSoundPresetId(sound.id),
      })
    } catch {
      // sounds.error 已经保存失败原因，设置面板直接展示。
    }
  }

  async function deleteSound(id: string) {
    try {
      await sounds.removeSound(id)
      if (settings.settings.value.soundPreset === customSoundPresetId(id)) {
        patch({ soundPreset: 'piano' })
      }
    } catch {
      // sounds.error 已经保存失败原因，设置面板直接展示。
    }
  }

  function reset() {
    settings.reset()
  }

  const panelProps = computed(() => ({
    feedback: settings.settings.value,
    sounds: sounds.sounds.value,
    soundsLoading: sounds.loading.value,
    soundsImporting: sounds.importing.value,
    soundsError: sounds.error.value,
  }))

  const panelEvents = {
    'update:feedback': update,
    'import-sound': importSound,
    'delete-sound': deleteSound,
    'preview-sound': typing.previewSound,
    'preview-effect': typing.previewEffect,
  }

  return {
    effects,
    setEffects,
    onTyping: typing.onTyping,
    reset,
    panelProps,
    panelEvents,
  }
}
