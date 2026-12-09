import { computed, ref } from 'vue'

import {
  BUILTIN_SENSITIVE_WORDS,
  isSensitiveCategory,
  SENSITIVE_CATEGORY_LABELS,
  type SensitiveCategory,
} from '@/features/writer/data/sensitiveWords'
import { getSetting, setSetting, SettingsKeys } from '@/services/settings'
import {
  defaultWriterSensitiveColor,
  normalizeWriterColor,
} from '@/theme/writerColors'

export interface CustomSensitiveWord {
  word: string
  category: SensitiveCategory
}

export interface WriterSensitiveWordsSettings {
  /** 是否在正文中实时高亮。 */
  enabled: boolean
  /** 是否启用内置词库。 */
  builtinEnabled: boolean
  /** 是否启用本地自定义词库。 */
  customEnabled: boolean
  /** 正文标记高亮颜色。 */
  highlightColor: string
  customWords: CustomSensitiveWord[]
  /** 被用户停用的内置词 id。 */
  disabledBuiltinIds: string[]
}

export interface ActiveSensitiveWord {
  word: string
  label: string
}

export const MIN_CUSTOM_WORD_LENGTH = 2
export const MAX_CUSTOM_WORD_LENGTH = 128
export const MAX_CUSTOM_WORDS = 500

export const DEFAULT_WRITER_SENSITIVE_WORDS: WriterSensitiveWordsSettings = {
  enabled: false,
  builtinEnabled: true,
  customEnabled: true,
  highlightColor: defaultWriterSensitiveColor,
  customWords: [],
  disabledBuiltinIds: [],
}

const STORAGE_KEY = SettingsKeys.writerSensitiveWords
const BUILTIN_IDS = new Set(BUILTIN_SENSITIVE_WORDS.map((item) => item.id))

function normalizeWord(raw: unknown): string {
  return typeof raw === 'string' ? raw.trim().replace(/\s+/g, ' ') : ''
}

function isValidWord(word: string): boolean {
  return word.length >= MIN_CUSTOM_WORD_LENGTH && word.length <= MAX_CUSTOM_WORD_LENGTH
}

export function normalizeWriterSensitiveWords(raw: unknown): WriterSensitiveWordsSettings {
  if (!raw || typeof raw !== 'object') return { ...DEFAULT_WRITER_SENSITIVE_WORDS }

  const value = raw as Record<string, unknown>
  const seen = new Set<string>()
  const customWords: CustomSensitiveWord[] = []

  if (Array.isArray(value.customWords)) {
    for (const item of value.customWords) {
      if (!item || typeof item !== 'object') continue

      const entry = item as Record<string, unknown>
      const word = normalizeWord(entry.word)
      if (!isValidWord(word)) continue

      const key = word.toLowerCase()
      if (seen.has(key)) continue

      seen.add(key)
      customWords.push({
        word,
        category: isSensitiveCategory(entry.category) ? entry.category : 'other',
      })

      if (customWords.length >= MAX_CUSTOM_WORDS) break
    }
  }

  const disabledBuiltinIds = Array.isArray(value.disabledBuiltinIds)
    ? [
        ...new Set(
          value.disabledBuiltinIds.filter(
            (id): id is string => typeof id === 'string' && BUILTIN_IDS.has(id),
          ),
        ),
      ]
    : []

  return {
    enabled: value.enabled === true,
    builtinEnabled: value.builtinEnabled !== false,
    customEnabled: value.customEnabled !== false,
    highlightColor: normalizeWriterColor(value.highlightColor, defaultWriterSensitiveColor),
    customWords,
    disabledBuiltinIds,
  }
}

function loadSettings(): WriterSensitiveWordsSettings {
  try {
    const raw = getSetting(STORAGE_KEY)
    return raw
      ? normalizeWriterSensitiveWords(JSON.parse(raw))
      : { ...DEFAULT_WRITER_SENSITIVE_WORDS }
  } catch {
    return { ...DEFAULT_WRITER_SENSITIVE_WORDS }
  }
}

/** 本地敏感词库：内置词按 id 停用，自定义词随设置持久化，不上传任何内容。 */
export function useWriterSensitiveWords() {
  const settings = ref<WriterSensitiveWordsSettings>(loadSettings())

  const activeWords = computed<ActiveSensitiveWord[]>(() => {
    const result: ActiveSensitiveWord[] = []
    const seen = new Set<string>()

    if (settings.value.builtinEnabled) {
      const disabled = new Set(settings.value.disabledBuiltinIds)

      for (const item of BUILTIN_SENSITIVE_WORDS) {
        if (disabled.has(item.id)) continue

        const key = item.word.toLowerCase()
        if (seen.has(key)) continue

        seen.add(key)
        result.push({ word: item.word, label: SENSITIVE_CATEGORY_LABELS[item.category] })
      }
    }

    if (settings.value.customEnabled) {
      for (const item of settings.value.customWords) {
        const key = item.word.toLowerCase()
        if (seen.has(key)) continue

        seen.add(key)
        result.push({ word: item.word, label: SENSITIVE_CATEGORY_LABELS[item.category] })
      }
    }

    return result
  })

  const disabledBuiltinCount = computed(() => settings.value.disabledBuiltinIds.length)

  function persist(): void {
    try {
      setSetting(STORAGE_KEY, JSON.stringify(settings.value))
    } catch {
      // 写入失败保留当前会话内的词库设置。
    }
  }

  function setEnabled(enabled: boolean): void {
    settings.value = { ...settings.value, enabled }
    persist()
  }

  function setBuiltinEnabled(enabled: boolean): void {
    settings.value = { ...settings.value, builtinEnabled: enabled }
    persist()
  }

  function setCustomEnabled(enabled: boolean): void {
    settings.value = { ...settings.value, customEnabled: enabled }
    persist()
  }

  function setHighlightColor(color: string): void {
    settings.value = {
      ...settings.value,
      highlightColor: normalizeWriterColor(color, defaultWriterSensitiveColor),
    }
    persist()
  }

  function isBuiltinDisabled(id: string): boolean {
    return settings.value.disabledBuiltinIds.includes(id)
  }

  function toggleBuiltin(id: string): void {
    const disabled = new Set(settings.value.disabledBuiltinIds)

    if (disabled.has(id)) {
      disabled.delete(id)
    } else {
      disabled.add(id)
    }

    settings.value = { ...settings.value, disabledBuiltinIds: [...disabled] }
    persist()
  }

  function setAllBuiltinDisabled(disabled: boolean): void {
    settings.value = {
      ...settings.value,
      disabledBuiltinIds: disabled ? BUILTIN_SENSITIVE_WORDS.map((item) => item.id) : [],
    }
    persist()
  }

  function addCustomWord(word: string, category: SensitiveCategory): string | null {
    const normalized = normalizeWord(word)

    if (!isValidWord(normalized)) {
      return `请输入 ${MIN_CUSTOM_WORD_LENGTH}–${MAX_CUSTOM_WORD_LENGTH} 个字符的词`
    }

    const key = normalized.toLowerCase()

    if (settings.value.customWords.some((item) => item.word.toLowerCase() === key)) {
      return '该词已在自定义词库中'
    }

    if (BUILTIN_SENSITIVE_WORDS.some((item) => item.word.toLowerCase() === key)) {
      return '该词已在内置词库中'
    }

    if (settings.value.customWords.length >= MAX_CUSTOM_WORDS) {
      return `自定义词最多 ${MAX_CUSTOM_WORDS} 条`
    }

    settings.value = {
      ...settings.value,
      customWords: [
        ...settings.value.customWords,
        { word: normalized, category: isSensitiveCategory(category) ? category : 'other' },
      ],
    }
    persist()
    return null
  }

  function addCustomWords(words: string[], category: SensitiveCategory): number {
    const seen = new Set(settings.value.customWords.map((item) => item.word.toLowerCase()))
    const builtinKeys = new Set(BUILTIN_SENSITIVE_WORDS.map((item) => item.word.toLowerCase()))
    const next = [...settings.value.customWords]
    let added = 0

    for (const raw of words) {
      if (next.length >= MAX_CUSTOM_WORDS) break

      const word = normalizeWord(raw)
      const key = word.toLowerCase()

      if (!isValidWord(word) || seen.has(key) || builtinKeys.has(key)) continue

      seen.add(key)
      next.push({ word, category: isSensitiveCategory(category) ? category : 'other' })
      added += 1
    }

    if (added > 0) {
      settings.value = { ...settings.value, customWords: next }
      persist()
    }

    return added
  }

  function removeCustomWord(word: string): void {
    const key = word.toLowerCase()

    settings.value = {
      ...settings.value,
      customWords: settings.value.customWords.filter((item) => item.word.toLowerCase() !== key),
    }
    persist()
  }

  function clearCustomWords(): void {
    settings.value = { ...settings.value, customWords: [] }
    persist()
  }

  return {
    settings,
    activeWords,
    disabledBuiltinCount,
    setEnabled,
    setBuiltinEnabled,
    setCustomEnabled,
    setHighlightColor,
    isBuiltinDisabled,
    toggleBuiltin,
    setAllBuiltinDisabled,
    addCustomWord,
    addCustomWords,
    removeCustomWord,
    clearCustomWords,
  }
}
