import { computed, ref } from 'vue'

import { getSetting, setSetting, SettingsKeys } from '@/services/settings'
import { normalizeHexColor } from '@/theme/colorMath'
import {
  defaultWriterCaretColor,
  defaultWriterRuleColor,
  writerRgba,
} from '@/theme/writerColors'

export type WriterRuleStyle = 'solid' | 'long-dash' | 'short-dash' | 'double'
export type WriterRuleTone = 'border' | 'accent' | 'muted' | 'ink' | 'custom'
export type WriterCaretTone = 'accent' | 'ink' | 'custom'

export interface WriterTypography {
  fontFamily: string
  fontBold: boolean
  fontSize: number
  lineHeight: number
  letterSpacing: number
  contentWidth: number
  /** 段间空行数，只允许 0 或 1，保证横线间距不被打乱。 */
  paragraphSpacing: 0 | 1
  firstLineIndent: boolean
  ruledLines: boolean
  ruleStyle: WriterRuleStyle
  ruleThickness: 1 | 2
  ruleTone: WriterRuleTone
  ruleColor: string
  ruleOpacity: number
  ruleNearText: boolean
  caretTone: WriterCaretTone
  caretColor: string
}

export const DEFAULT_WRITER_TYPOGRAPHY: WriterTypography = {
  fontFamily: 'sans',
  fontBold: false,
  fontSize: 18,
  lineHeight: 1.9,
  letterSpacing: 0,
  contentWidth: 1400,
  paragraphSpacing: 0,
  firstLineIndent: true,
  ruledLines: true,
  ruleStyle: 'short-dash',
  ruleThickness: 1,
  ruleTone: 'border',
  ruleColor: defaultWriterRuleColor,
  ruleOpacity: 0.55,
  ruleNearText: false,
  caretTone: 'accent',
  caretColor: defaultWriterCaretColor,
}

const LEGACY_DEFAULT_CONTENT_WIDTHS = new Set([720, 760, 1100])

// 只用系统字体：中文优先，英文回退；不打包商业字体。
export const WRITER_FONT_STACKS: Record<string, string> = {
  sans: "'PingFang SC', 'Microsoft YaHei', 'Segoe UI', system-ui, sans-serif",
  serif: "'Songti SC', 'SimSun', 'Source Han Serif SC', 'Noto Serif SC', serif",
  kai: "'KaiTi', 'STKaiti', 'KaiTi_GB2312', 'Songti SC', serif",
}

const IMPORTED_FAMILY_PREFIX = 'imported:'
const IMPORTED_FAMILY_ID_RE = /^[a-z0-9-]{1,64}$/i

const FONT_SIZE_RANGE = [14, 28] as const
const LINE_HEIGHT_RANGE = [1.4, 2.4] as const
const LETTER_SPACING_RANGE = [0, 0.3] as const
export const WRITER_CONTENT_WIDTH_RANGE = [520, 4000] as const
const RULE_OPACITY_RANGE = [0.1, 1] as const

const STORAGE_KEY = SettingsKeys.writerTypography

/** 导入字体在 CSS 中使用的安全字体族名。 */
export function importedFontFamily(id: string): string {
  return `ripple-writer-font-${id.replace(/[^a-z0-9-]/gi, '')}`
}

export function writerFontStack(fontFamily: string): string {
  if (fontFamily.startsWith(IMPORTED_FAMILY_PREFIX)) {
    const id = fontFamily.slice(IMPORTED_FAMILY_PREFIX.length)
    return `'${importedFontFamily(id)}', 'PingFang SC', 'Microsoft YaHei', system-ui, sans-serif`
  }

  return WRITER_FONT_STACKS[fontFamily] ?? WRITER_FONT_STACKS.sans
}

/**
 * 校验并收敛排版设置。数据库中可能残留旧版本或手工修改的值，
 * 读取时必须逐项兜底，避免 NaN / 负数字号把编辑器撑坏。
 */
export function normalizeWriterTypography(raw: unknown): WriterTypography {
  if (!raw || typeof raw !== 'object') return { ...DEFAULT_WRITER_TYPOGRAPHY }

  const value = raw as Record<string, unknown>
  const fontFamily = normalizeFontFamily(value.fontFamily)

  return {
    fontFamily,
    fontBold:
      typeof value.fontBold === 'boolean'
        ? value.fontBold
        : DEFAULT_WRITER_TYPOGRAPHY.fontBold,
    fontSize: clampNumber(
      value.fontSize,
      FONT_SIZE_RANGE[0],
      FONT_SIZE_RANGE[1],
      DEFAULT_WRITER_TYPOGRAPHY.fontSize,
    ),
    lineHeight: clampNumber(
      value.lineHeight,
      LINE_HEIGHT_RANGE[0],
      LINE_HEIGHT_RANGE[1],
      DEFAULT_WRITER_TYPOGRAPHY.lineHeight,
    ),
    letterSpacing: clampNumber(
      value.letterSpacing,
      LETTER_SPACING_RANGE[0],
      LETTER_SPACING_RANGE[1],
      DEFAULT_WRITER_TYPOGRAPHY.letterSpacing,
    ),
    contentWidth: clampNumber(
      value.contentWidth,
      WRITER_CONTENT_WIDTH_RANGE[0],
      WRITER_CONTENT_WIDTH_RANGE[1],
      DEFAULT_WRITER_TYPOGRAPHY.contentWidth,
    ),
    paragraphSpacing:
      typeof value.paragraphSpacing === 'number' && value.paragraphSpacing >= 0.5 ? 1 : 0,
    firstLineIndent:
      typeof value.firstLineIndent === 'boolean'
        ? value.firstLineIndent
        : DEFAULT_WRITER_TYPOGRAPHY.firstLineIndent,
    ruledLines:
      typeof value.ruledLines === 'boolean'
        ? value.ruledLines
        : DEFAULT_WRITER_TYPOGRAPHY.ruledLines,
    ruleStyle: normalizeRuleStyle(value.ruleStyle),
    ruleThickness: value.ruleThickness === 2 ? 2 : 1,
    ruleTone: normalizeRuleTone(value.ruleTone),
    ruleColor: normalizeHexColor(
      value.ruleColor,
      DEFAULT_WRITER_TYPOGRAPHY.ruleColor,
    ),
    ruleOpacity: clampNumber(
      value.ruleOpacity,
      RULE_OPACITY_RANGE[0],
      RULE_OPACITY_RANGE[1],
      DEFAULT_WRITER_TYPOGRAPHY.ruleOpacity,
    ),
    ruleNearText:
      typeof value.ruleNearText === 'boolean'
        ? value.ruleNearText
        : DEFAULT_WRITER_TYPOGRAPHY.ruleNearText,
    caretTone: normalizeCaretTone(value.caretTone),
    caretColor: normalizeHexColor(
      value.caretColor,
      DEFAULT_WRITER_TYPOGRAPHY.caretColor,
    ),
  }
}

function normalizeFontFamily(input: unknown): string {
  if (typeof input !== 'string') return DEFAULT_WRITER_TYPOGRAPHY.fontFamily
  if (input === 'sans' || input === 'serif' || input === 'kai') return input

  if (input.startsWith(IMPORTED_FAMILY_PREFIX)) {
    const id = input.slice(IMPORTED_FAMILY_PREFIX.length)
    if (IMPORTED_FAMILY_ID_RE.test(id)) return `${IMPORTED_FAMILY_PREFIX}${id}`
  }

  return DEFAULT_WRITER_TYPOGRAPHY.fontFamily
}

function normalizeRuleStyle(input: unknown): WriterRuleStyle {
  if (input === 'solid' || input === 'long-dash' || input === 'double') return input
  if (input === 'dashed' || input === 'short-dash') return 'short-dash'
  return DEFAULT_WRITER_TYPOGRAPHY.ruleStyle
}

function normalizeRuleTone(input: unknown): WriterRuleTone {
  if (input === 'accent' || input === 'muted' || input === 'ink' || input === 'custom') {
    return input
  }

  return 'border'
}

function normalizeCaretTone(input: unknown): WriterCaretTone {
  if (input === 'ink' || input === 'custom') return input
  return 'accent'
}

function clampNumber(
  input: unknown,
  min: number,
  max: number,
  fallback: number,
): number {
  if (typeof input !== 'number' || !Number.isFinite(input)) return fallback
  return Math.min(max, Math.max(min, input))
}

function loadTypography(): WriterTypography {
  try {
    const raw = getSetting(STORAGE_KEY)
    if (!raw) return { ...DEFAULT_WRITER_TYPOGRAPHY }

    const normalized = normalizeWriterTypography(JSON.parse(raw))

    // 旧默认行宽是 720 / 760 / 1100；升级后默认改为接近参考软件的宽版面。
    if (LEGACY_DEFAULT_CONTENT_WIDTHS.has(normalized.contentWidth)) {
      normalized.contentWidth = DEFAULT_WRITER_TYPOGRAPHY.contentWidth
    }

    return normalized
  } catch {
    return { ...DEFAULT_WRITER_TYPOGRAPHY }
  }
}

function tokenRuleColor(tone: WriterRuleTone): string {
  switch (tone) {
    case 'accent':
      return 'var(--ripple-accent)'
    case 'muted':
      return 'var(--ripple-muted)'
    case 'ink':
      return 'var(--ripple-text)'
    default:
      return 'var(--ripple-border)'
  }
}

export function resolveRuleColor(typography: WriterTypography): string {
  const alpha = typography.ruleOpacity

  if (typography.ruleTone === 'custom') {
    return writerRgba(typography.ruleColor, alpha)
  }

  const base = tokenRuleColor(typography.ruleTone)
  return `color-mix(in srgb, ${base} ${Math.round(alpha * 100)}%, transparent)`
}

export function resolveCaretColor(typography: WriterTypography): string {
  if (typography.caretTone === 'custom') return typography.caretColor
  if (typography.caretTone === 'ink') return 'var(--ripple-text)'
  return 'var(--ripple-accent)'
}

export function useWriterTypography() {
  const typography = ref<WriterTypography>(loadTypography())

  const style = computed<Record<string, string>>(() => ({
    '--writer-font-family': writerFontStack(typography.value.fontFamily),
    '--writer-font-weight': typography.value.fontBold ? '600' : '400',
    '--writer-font-size': `${typography.value.fontSize}px`,
    '--writer-line-height': String(typography.value.lineHeight),
    '--writer-letter-spacing': `${typography.value.letterSpacing}em`,
    '--writer-content-width': `${typography.value.contentWidth}px`,
    '--writer-paragraph-spacing': String(typography.value.paragraphSpacing),
    '--writer-first-line-indent': typography.value.firstLineIndent ? '2em' : '0',
    '--writer-grid-size': `${(
      typography.value.fontSize * typography.value.lineHeight
    ).toFixed(2)}px`,
    '--writer-rule-thickness': `${typography.value.ruleThickness}px`,
    '--writer-rule-color': resolveRuleColor(typography.value),
    '--writer-rule-offset': typography.value.ruleNearText ? '4px' : '0px',
    '--writer-caret-color': resolveCaretColor(typography.value),
  }))

  function update(next: WriterTypography): void {
    typography.value = normalizeWriterTypography(next)
    persist()
  }

  function updatePartial(partial: Partial<WriterTypography>): void {
    update({ ...typography.value, ...partial })
  }

  function reset(): void {
    typography.value = { ...DEFAULT_WRITER_TYPOGRAPHY }
    persist()
  }

  function persist(): void {
    try {
      setSetting(STORAGE_KEY, JSON.stringify(typography.value))
    } catch {
      // 设置写入失败不阻断排版调整。
    }
  }

  return { typography, style, update, updatePartial, reset }
}
