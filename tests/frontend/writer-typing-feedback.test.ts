import { ref } from 'vue'
import { afterEach, describe, expect, it, vi } from 'vitest'

import {
  useWriterTypingFeedback,
  type TypingEffectsHandle,
} from '@/features/writer/composables/useWriterTypingFeedback'
import type { WriterFeedbackSettings } from '@/features/writer/composables/useWriterFeedbackSettings'
import type { WriterSound } from '@/types/app'

afterEach(() => {
  vi.useRealTimers()
  document.body.innerHTML = ''
})

function setup(overrides: Partial<WriterFeedbackSettings> = {}) {
  const settings = ref<WriterFeedbackSettings>({
    soundEnabled: false,
    soundPreset: 'piano',
    volume: 0.6,
    playbackRate: 1,
    effectPreset: 'bubbles',
    ...overrides,
  })
  const sounds = ref<WriterSound[]>([])
  const spawn = vi.fn()
  const effects = ref<TypingEffectsHandle | null>({ spawn })
  const feedback = useWriterTypingFeedback({ settings, sounds, effects })
  return { settings, effects, spawn, feedback }
}

function stubEditor(): void {
  const editor = document.createElement('div')
  editor.className = 'writer-editor'
  editor.getBoundingClientRect = () =>
    ({
      left: 200,
      top: 100,
      width: 600,
      height: 500,
      right: 800,
      bottom: 600,
      x: 200,
      y: 100,
      toJSON: () => ({}),
    }) as DOMRect
  document.body.appendChild(editor)
}

describe('useWriterTypingFeedback', () => {
  it('previews three times near the writing area', () => {
    vi.useFakeTimers()
    stubEditor()
    const { spawn, feedback } = setup()

    feedback.previewEffect()
    expect(spawn).not.toHaveBeenCalled()

    vi.advanceTimersByTime(600)
    expect(spawn).toHaveBeenCalledTimes(3)
    expect(spawn.mock.calls.map((call) => call[0])).toEqual([464, 500, 536])
    expect(spawn.mock.calls[0][1]).toBe(310)
    expect(spawn.mock.calls[0][2]).toBe('bubbles')
    expect(spawn.mock.calls[1][3]).toBe('预览')
  })

  it('falls back to the window centre without an editor', () => {
    vi.useFakeTimers()
    const { spawn, feedback } = setup()

    feedback.previewEffect()
    vi.advanceTimersByTime(600)

    expect(spawn).toHaveBeenCalledTimes(3)
    expect(spawn.mock.calls[1][0]).toBe(window.innerWidth / 2)
    expect(spawn.mock.calls[1][1]).toBe(window.innerHeight / 2)
  })

  it('spawns on insert and throttles rapid keystrokes', () => {
    vi.useFakeTimers()
    vi.advanceTimersByTime(100)
    const { spawn, feedback } = setup()
    const event = { text: '字', clientX: 300, clientY: 200, source: 'insert' as const }

    feedback.onTyping(event)
    feedback.onTyping(event)
    expect(spawn).toHaveBeenCalledTimes(1)
    expect(spawn).toHaveBeenCalledWith(300, 200, 'bubbles', '字')

    vi.advanceTimersByTime(40)
    feedback.onTyping(event)
    expect(spawn).toHaveBeenCalledTimes(2)
  })

  it('ignores paste, drop and disabled effects', () => {
    vi.useFakeTimers()
    vi.advanceTimersByTime(100)
    const { spawn, feedback } = setup()

    feedback.onTyping({ text: '字', clientX: 1, clientY: 2, source: 'paste' })
    feedback.onTyping({ text: '字', clientX: 1, clientY: 2, source: 'drop' })
    feedback.previewEffect()
    vi.advanceTimersByTime(600)
    expect(spawn).toHaveBeenCalledTimes(3)

    const quiet = setup({ effectPreset: 'none' })
    quiet.feedback.onTyping({ text: '字', clientX: 1, clientY: 2, source: 'insert' })
    quiet.feedback.previewEffect()
    vi.advanceTimersByTime(600)
    expect(quiet.spawn).not.toHaveBeenCalled()
  })
})
