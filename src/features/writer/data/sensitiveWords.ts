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
 * 各平台审核标准不同，本表不代表任何平台的官方词库；请按目标平台自行增删。
 * 为避免误报，刻意不收录「杀」「血」「赌」这类单字和常见中性词。
 */
export const BUILTIN_SENSITIVE_WORDS: ReadonlyArray<BuiltinSensitiveWord> = [
  // 色情低俗
  { id: 'porn-01', word: '色情', category: 'porn' },
  { id: 'porn-02', word: '情色', category: 'porn' },
  { id: 'porn-03', word: '裸聊', category: 'porn' },
  { id: 'porn-04', word: '裸照', category: 'porn' },
  { id: 'porn-05', word: '一夜情', category: 'porn' },
  { id: 'porn-06', word: '卖淫', category: 'porn' },
  { id: 'porn-07', word: '嫖娼', category: 'porn' },
  { id: 'porn-08', word: '援交', category: 'porn' },
  { id: 'porn-09', word: '乱伦', category: 'porn' },
  { id: 'porn-10', word: '迷奸', category: 'porn' },
  { id: 'porn-11', word: '强奸', category: 'porn' },
  { id: 'porn-12', word: '春药', category: 'porn' },
  { id: 'porn-13', word: '催情药', category: 'porn' },
  { id: 'porn-14', word: '成人视频', category: 'porn' },
  { id: 'porn-15', word: '黄色网站', category: 'porn' },
  { id: 'porn-16', word: '约炮', category: 'porn' },

  // 暴力血腥
  { id: 'violence-01', word: '肢解', category: 'violence' },
  { id: 'violence-02', word: '分尸', category: 'violence' },
  { id: 'violence-03', word: '碎尸', category: 'violence' },
  { id: 'violence-04', word: '虐杀', category: 'violence' },
  { id: 'violence-05', word: '虐童', category: 'violence' },
  { id: 'violence-06', word: '灭门', category: 'violence' },
  { id: 'violence-07', word: '屠杀', category: 'violence' },
  { id: 'violence-08', word: '开膛破肚', category: 'violence' },
  { id: 'violence-09', word: '血腥', category: 'violence' },
  { id: 'violence-10', word: '自杀教程', category: 'violence' },

  // 赌博违禁
  { id: 'gambling-01', word: '赌博', category: 'gambling' },
  { id: 'gambling-02', word: '赌场', category: 'gambling' },
  { id: 'gambling-03', word: '网络赌博', category: 'gambling' },
  { id: 'gambling-04', word: '博彩', category: 'gambling' },
  { id: 'gambling-05', word: '六合彩', category: 'gambling' },
  { id: 'gambling-06', word: '时时彩', category: 'gambling' },
  { id: 'gambling-07', word: '线上投注', category: 'gambling' },
  { id: 'gambling-08', word: '网络棋牌', category: 'gambling' },
  { id: 'gambling-09', word: '洗钱', category: 'gambling' },
  { id: 'gambling-10', word: '私彩', category: 'gambling' },

  // 违法犯罪
  { id: 'illegal-01', word: '毒品', category: 'illegal' },
  { id: 'illegal-02', word: '冰毒', category: 'illegal' },
  { id: 'illegal-03', word: '海洛因', category: 'illegal' },
  { id: 'illegal-04', word: '摇头丸', category: 'illegal' },
  { id: 'illegal-05', word: '大麻', category: 'illegal' },
  { id: 'illegal-06', word: '可卡因', category: 'illegal' },
  { id: 'illegal-07', word: 'K粉', category: 'illegal' },
  { id: 'illegal-08', word: '制毒', category: 'illegal' },
  { id: 'illegal-09', word: '贩毒', category: 'illegal' },
  { id: 'illegal-10', word: '枪支', category: 'illegal' },
  { id: 'illegal-11', word: '弹药', category: 'illegal' },
  { id: 'illegal-12', word: '自制炸药', category: 'illegal' },
  { id: 'illegal-13', word: '买卖枪支', category: 'illegal' },
  { id: 'illegal-14', word: '代开发票', category: 'illegal' },
  { id: 'illegal-15', word: '办假证', category: 'illegal' },
]
