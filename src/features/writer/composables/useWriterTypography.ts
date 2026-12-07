import { computed, ref } from 'vue'

import { getSetting, setSetting, SettingsKeys } from '@/services/settings'

export type WriterFontFamily = 'sans' | 'serif'
export type WriterRuleStyle = 'solid' | 'dashed'
export type WriterRuleTone = 'border' | 'accent' | 'muted' | 'ink'

export interface WriterTypography {
  fontFamily: WriterFontFamily
  fontSize: number
  lineHeight: number
  contentWidth: number
  paragraphSpacing: number
  firstLineIndent: boolean
  ruledLines: boolean
  ruleStyle: WriterRuleStyle
  ruleThickness: 1 | 2
  ruleTone: WriterRuleTone
}

export const DEFAULT_WRITER_TYPOGRAPHY: WriterTypography = {
  fontFamily: 'sans',
  fontSize: 18,
  lineHeight: 1.9,
  contentWidth: 1400,
  paragraphSpacing: 0,
  firstLineIndent: true,
  ruledLines: true,
  ruleStyle: 'dashed',
  ruleThickness: 1,
  ruleTone: 'border',
}

const LEGACY_DEFAULT_CONTENT_WIDTHS = new Set([720, 760, 1100])

// 只用系统字体：中文优先，英文回退；不打包商业字体。
export const WRITER_FONT_STACKS: Record<WriterFontFamily, string> = {
  sans: "'PingFang SC', 'Microsoft YaHei', 'Segoe UI', system-ui, sans-serif",
  serif: "'Songti SC', 'SimSun', 'Source Han Serif SC', 'Noto Serif SC', serif",
}

const FONT_SIZE_RANGE = [14, 28] as const
const LINE_HEIGHT_RANGE = [1.4, 2.4] as const
const CONTENT_WIDTH_RANGE = [520, 1600] as const
const PARAGRAPH_SPACING_RANGE = [0, 2] as const

const STORAGE_KEY = SettingsKeys.writerTypography

/**
 * 校验并收敛排版设置。数据库中可能残留旧版本或手工修改的值，
 * 读取时必须逐项兜底，避免 NaN / 负数字号把编辑器撑坏。
 */
export function normalizeWriterTypography(raw: unknown): WriterTypography {
  if (!raw || typeof raw !== 'object') return { ...DEFAULT_WRITER_TYPOGRAPHY }

  const value = raw as Record<string, unknown>

  return {
    fontFamily: value.fontFamily === 'serif' ? 'serif' : 'sans',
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
    contentWidth: clampNumber(
      value.contentWidth,
      CONTENT_WIDTH_RANGE[0],
      CONTENT_WIDTH_RANGE[1],
      DEFAULT_WRITER_TYPOGRAPHY.contentWidth,
    ),
    paragraphSpacing: clampNumber(
      value.paragraphSpacing,
      PARAGRAPH_SPACING_RANGE[0],
      PARAGRAPH_SPACING_RANGE[1],
      DEFAULT_WRITER_TYPOGRAPHY.paragraphSpacing,
    ),
    firstLineIndent:
      typeof value.firstLineIndent === 'boolean'
        ? value.firstLineIndent
        : DEFAULT_WRITER_TYPOGRAPHY.firstLineIndent,
    ruledLines:
      typeof value.ruledLines === 'boolean'
        ? value.ruledLines
        : DEFAULT_WRITER_TYPOGRAPHY.ruledLines,
    ruleStyle: value.ruleStyle === 'solid' ? 'solid' : 'dashed',
    ruleThickness: value.ruleThickness === 2 ? 2 : 1,
    ruleTone:
      value.ruleTone === 'accent' ||
      value.ruleTone === 'muted' ||
      value.ruleTone === 'ink'
        ? value.ruleTone
        : 'border',
  }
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

function ruleColor(tone: WriterRuleTone): string {
  switch (tone) {
    case 'accent':
      return 'var(--ripple-accent)'
    case 'muted':
      return 'var(--ripple-muted)'
    case 'ink':
      return 'color-mix(in srgb, var(--ripple-text) 24%, transparent)'
    default:
      return 'var(--ripple-border)'
  }
}

export function useWriterTypography() {
  const typography = ref<WriterTypography>(loadTypography())

  const style = computed<Record<string, string>>(() => ({
    '--writer-font-family': WRITER_FONT_STACKS[typography.value.fontFamily],
    '--writer-font-size': `${typography.value.fontSize}px`,
    '--writer-line-height': String(typography.value.lineHeight),
    '--writer-content-width': `${typography.value.contentWidth}px`,
    '--writer-paragraph-spacing': `${typography.value.paragraphSpacing}em`,
    '--writer-first-line-indent': typography.value.firstLineIndent ? '2em' : '0',
    '--writer-grid-size': `${typography.value.fontSize * typography.value.lineHeight}px`,
    '--writer-rule-thickness': `${typography.value.ruleThickness}px`,
    '--writer-rule-color': ruleColor(typography.value.ruleTone),
  }))

  function update(next: WriterTypography): void {
    typography.value = normalizeWriterTypography(next)
    persist()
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

  return { typography, style, update, reset }
}
