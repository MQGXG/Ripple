export const BUILTIN_SOUND_PRESETS = [
  { id: 'piano', label: '钢琴' },
  { id: 'spring', label: '泉水' },
  { id: 'waterdrop', label: '水滴' },
  { id: 'sword', label: '剑气' },
  { id: 'woodfish', label: '木鱼' },
  { id: 'typewriter', label: '打字机' },
] as const

export type BuiltinSoundPreset = (typeof BUILTIN_SOUND_PRESETS)[number]['id']

export const EFFECT_PRESETS = [
  { id: 'none', label: '关闭特效' },
  { id: 'confetti', label: '彩纸纷飞' },
  { id: 'ink', label: '墨韵涟漪' },
  { id: 'galaxy', label: '星河流光' },
  { id: 'bubbles', label: '心意气泡' },
  { id: 'echo', label: '字影回声' },
] as const

export type WriterEffectPreset = (typeof EFFECT_PRESETS)[number]['id']

const BUILTIN_IDS = new Set<string>(BUILTIN_SOUND_PRESETS.map((preset) => preset.id))
const EFFECT_IDS = new Set<string>(EFFECT_PRESETS.map((preset) => preset.id))

export function isBuiltinSoundPreset(value: string): value is BuiltinSoundPreset {
  return BUILTIN_IDS.has(value)
}

export function isWriterEffectPreset(value: string): value is WriterEffectPreset {
  return EFFECT_IDS.has(value)
}

export function customSoundPresetId(id: string): string {
  return `custom:${id}`
}

export function customSoundIdOf(preset: string): string | null {
  return preset.startsWith('custom:') ? preset.slice('custom:'.length) : null
}

export function soundPresetLabel(preset: string): string {
  const builtin = BUILTIN_SOUND_PRESETS.find((item) => item.id === preset)
  if (builtin) return builtin.label
  if (customSoundIdOf(preset)) return '导入音效'
  return '钢琴'
}

export function effectPresetLabel(preset: WriterEffectPreset): string {
  return EFFECT_PRESETS.find((item) => item.id === preset)?.label ?? '关闭特效'
}
