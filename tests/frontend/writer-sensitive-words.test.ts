import { beforeEach, describe, expect, it, vi } from 'vitest'

const { getSetting, setSetting } = vi.hoisted(() => ({
  getSetting: vi.fn(),
  setSetting: vi.fn(),
}))

vi.mock('@/services/settings', () => ({
  getSetting,
  setSetting,
  SettingsKeys: {
    writerSensitiveWords: 'ui.writer.sensitiveWords',
  },
}))

import { BUILTIN_SENSITIVE_WORDS } from '@/features/writer/data/sensitiveWords'
import {
  MAX_CUSTOM_WORDS,
  normalizeWriterSensitiveWords,
  useWriterSensitiveWords,
} from '@/features/writer/composables/useWriterSensitiveWords'

describe('useWriterSensitiveWords', () => {
  beforeEach(() => {
    getSetting.mockReset().mockReturnValue(null)
    setSetting.mockReset()
  })

  it('defaults to off, keeps the builtin library enabled', () => {
    const words = useWriterSensitiveWords()

    expect(words.settings.value.enabled).toBe(false)
    expect(words.settings.value.builtinEnabled).toBe(true)
    expect(words.settings.value.customEnabled).toBe(true)
    expect(words.settings.value.highlightColor).toBe('#e6b84a')
    expect(words.activeWords.value).toHaveLength(BUILTIN_SENSITIVE_WORDS.length)
  })

  it('normalizes persisted custom words and disabled ids', () => {
    const normalized = normalizeWriterSensitiveWords({
      enabled: true,
      builtinEnabled: false,
      customWords: [
        { word: '  自定义词  ', category: 'porn' },
        { word: '自定义词', category: 'illegal' },
        { word: 'x', category: 'other' },
        { word: '', category: 'other' },
      ],
      disabledBuiltinIds: ['porn-01', 'porn-01', 'unknown-id', 3],
    })

    expect(normalized.enabled).toBe(true)
    expect(normalized.builtinEnabled).toBe(false)
    expect(normalized.customWords).toEqual([{ word: '自定义词', category: 'porn' }])
    expect(normalized.disabledBuiltinIds).toEqual(['porn-01'])
  })

  it('persists the detection toggle', () => {
    const words = useWriterSensitiveWords()

    words.setEnabled(true)

    expect(words.settings.value.enabled).toBe(true)
    expect(setSetting).toHaveBeenCalledWith(
      'ui.writer.sensitiveWords',
      expect.stringContaining('"enabled":true'),
    )
  })

  it('disables a builtin word without affecting custom words', () => {
    const words = useWriterSensitiveWords()
    const first = BUILTIN_SENSITIVE_WORDS[0]

    words.toggleBuiltin(first.id)

    expect(words.isBuiltinDisabled(first.id)).toBe(true)
    expect(words.activeWords.value).toHaveLength(BUILTIN_SENSITIVE_WORDS.length - 1)

    words.setAllBuiltinDisabled(true)
    expect(words.activeWords.value).toHaveLength(0)

    words.setAllBuiltinDisabled(false)
    expect(words.activeWords.value).toHaveLength(BUILTIN_SENSITIVE_WORDS.length)
  })

  it('updates the highlight color and rejects invalid values', () => {
    const words = useWriterSensitiveWords()

    words.setHighlightColor('#5b8ff9')
    expect(words.settings.value.highlightColor).toBe('#5b8ff9')

    words.setHighlightColor('red')
    expect(words.settings.value.highlightColor).toBe('#e6b84a')
  })

  it('can exclude the custom library from detection', () => {
    const words = useWriterSensitiveWords()
    words.addCustomWord('甲词', 'other')

    expect(words.activeWords.value).toHaveLength(BUILTIN_SENSITIVE_WORDS.length + 1)

    words.setCustomEnabled(false)

    expect(words.activeWords.value).toHaveLength(BUILTIN_SENSITIVE_WORDS.length)
    expect(words.activeWords.value.some((item) => item.word === '甲词')).toBe(false)
  })

  it('validates, deduplicates and removes custom words', () => {
    const words = useWriterSensitiveWords()

    expect(words.addCustomWord('单', 'other')).toContain('2–128')
    expect(words.addCustomWord('赌博', 'gambling')).toContain('内置词库')
    expect(words.addCustomWord('我的雷点', 'other')).toBeNull()
    expect(words.addCustomWord('我的雷点', 'other')).toContain('已在自定义词库')
    expect(words.settings.value.customWords).toEqual([{ word: '我的雷点', category: 'other' }])

    words.removeCustomWord('我的雷点')
    expect(words.settings.value.customWords).toEqual([])
  })

  it('imports words in bulk with deduplication and category assignment', () => {
    const words = useWriterSensitiveWords()

    const added = words.addCustomWords(
      ['甲词', '乙词', '甲词', '赌博', 'a', '丙词'],
      'violence',
    )

    expect(added).toBe(3)
    expect(words.settings.value.customWords.map((item) => item.word)).toEqual([
      '甲词',
      '乙词',
      '丙词',
    ])
    expect(words.settings.value.customWords.every((item) => item.category === 'violence')).toBe(true)
    expect(words.activeWords.value).toHaveLength(BUILTIN_SENSITIVE_WORDS.length + 3)
  })

  it('caps imported custom words at the limit', () => {
    const words = useWriterSensitiveWords()
    const input = Array.from({ length: MAX_CUSTOM_WORDS + 20 }, (_, index) => `自定义${index}`)

    const added = words.addCustomWords(input, 'other')

    expect(added).toBe(MAX_CUSTOM_WORDS)
    expect(words.settings.value.customWords).toHaveLength(MAX_CUSTOM_WORDS)
  })

  it('clears custom words', () => {
    const words = useWriterSensitiveWords()
    words.addCustomWord('甲词', 'other')
    words.addCustomWord('乙词', 'other')

    words.clearCustomWords()

    expect(words.settings.value.customWords).toEqual([])
  })
})
