export type TermColor =
  | 'cinnabar'
  | 'amber'
  | 'olive'
  | 'jade'
  | 'teal'
  | 'azure'
  | 'indigo'
  | 'plum'
  | 'gold'
  | 'rose'

export interface TermColorOption {
  key: TermColor
  label: string
}

export const termColors: TermColorOption[] = [
  { key: 'cinnabar', label: '朱砂' },
  { key: 'amber', label: '琥珀' },
  { key: 'olive', label: '橄榄' },
  { key: 'jade', label: '青玉' },
  { key: 'teal', label: '青碧' },
  { key: 'azure', label: '天青' },
  { key: 'indigo', label: '靛蓝' },
  { key: 'plum', label: '紫梅' },
  { key: 'gold', label: '秋金' },
  { key: 'rose', label: '玫红' },
]

export function termColorVar(color: string): string {
  return `--ripple-term-${color}`
}

export function isTermColor(value: string): value is TermColor {
  return termColors.some((color) => color.key === value)
}
