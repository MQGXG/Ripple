import builtinWords from './builtinSensitiveWords.json'

export type SensitiveCategory = 'porn' | 'violence' | 'gambling' | 'illegal' | 'other'

export interface SensitiveWordCategoryMeta {
  id: SensitiveCategory
  label: string
}

export interface BuiltinSensitiveWord {
  id: string
  word: string
  category: SensitiveCategory
}

export const SENSITIVE_CATEGORIES: ReadonlyArray<SensitiveWordCategoryMeta> = [
  { id: 'porn', label: '色情低俗' },
  { id: 'violence', label: '暴力血腥' },
  { id: 'gambling', label: '赌博违禁' },
  { id: 'illegal', label: '违法犯罪' },
  { id: 'other', label: '其他' },
]

export const SENSITIVE_CATEGORY_LABELS: Record<SensitiveCategory, string> = {
  porn: '色情低俗',
  violence: '暴力血腥',
  gambling: '赌博违禁',
  illegal: '违法犯罪',
  other: '其他',
}

export function isSensitiveCategory(value: unknown): value is SensitiveCategory {
  return (
    value === 'porn' ||
    value === 'violence' ||
    value === 'gambling' ||
    value === 'illegal' ||
    value === 'other'
  )
}

/**
 * 内置示例词库：只覆盖各平台较常见的高风险词，供本地写作自查。
 * 词条数据位于同目录 builtinSensitiveWords.json，便于单独维护；随应用打包，运行时只读。
 * 各平台审核标准不同，本表不代表任何平台的官方词库；请按目标平台自行增删。
 * 为避免误报，刻意不收录「杀」「血」「赌」这类单字和常见中性词。
 */
export const BUILTIN_SENSITIVE_WORDS: ReadonlyArray<BuiltinSensitiveWord> =
  builtinWords as ReadonlyArray<BuiltinSensitiveWord>
