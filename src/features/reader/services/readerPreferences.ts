import { ref } from 'vue'
import { getSetting, setSetting, SettingsKeys } from '@/services/settings'
import { defaultReaderPaletteId, readerPalettes } from '@/theme/readerPalettes'
import { normalizeHexColor } from '@/theme/colorMath'
import {
  defaultSelectionActions,
  normalizeSelectionActions,
  type ReaderSelectionAction,
} from './selectionToolbar'
import { autoScrollLimits, normalizeAutoScrollSpeed } from './autoScroll'
import { normalizeRsvpWpm, rsvpLimits } from './rsvp'
import type { ReaderFontFamily } from './readerStyles'
import type { ReaderFlow } from './readerTypes'

export type ReaderPaletteMode = 'follow' | 'light' | 'dark'
export type ReaderTextAlign = 'left' | 'justify'
export type ReaderFontWeight = 400 | 500 | 600

const defaultPalette =
  readerPalettes.find((palette) => palette.id === defaultReaderPaletteId) ?? readerPalettes[0]
export const defaultCustomBackgroundColor = defaultPalette.light.background

export interface ReaderPreferences {
  version: 1
  fontFamily: ReaderFontFamily
  fontSize: number
  fontWeight: ReaderFontWeight
  overrideBookFont: boolean
  letterSpacing: number
  lineHeight: number
  pageWidth: number
  horizontalInset: number
  verticalInset: number
  paragraphSpacing: number
  firstLineIndent: number
  wordSpacing: number
  textAlign: ReaderTextAlign
  readerFlow: ReaderFlow
  cjkWrapOptimize: boolean
  hideScrollbar: boolean
  autoNextChapter: boolean
  autoScrollSpeed: number
  rsvpWpm: number
  rsvpFontSize: number
  rsvpPunctuationPause: number
  autoHideCursor: boolean
  reverseWheel: boolean
  copyWithCitation: boolean
  stickyChapterTitle: boolean
  readingRuler: boolean
  rulerFocusLines: number
  rulerDimOpacity: number
  rulerDimStickyTitle: boolean
  rulerTransitionEnabled: boolean
  paletteId: string
  paletteMode: ReaderPaletteMode
  chromePinned: boolean
  pdfZoom: number
  pdfRotation: number
  customBackgroundEnabled: boolean
  customBackgroundColor: string
  customBackgroundOpacity: number
  inheritAppearanceBackground: boolean
  selectionActions: ReaderSelectionAction[]
}

export const readerPreferenceLimits = {
  fontSize: { min: 14, max: 30, step: 1 },
  letterSpacing: { min: -1, max: 4, step: 0.5 },
  lineHeight: { min: 1.4, max: 2.2, step: 0.1 },
  pageWidth: { min: 520, max: 920, step: 20 },
  horizontalInset: { min: 8, max: 80, step: 1 },
  verticalInset: { min: 0, max: 160, step: 4 },
  paragraphSpacing: { min: 0, max: 1.6, step: 0.1 },
  firstLineIndent: { min: 0, max: 4, step: 0.5 },
  wordSpacing: { min: 0, max: 8, step: 0.5 },
  rulerFocusLines: { min: 1, max: 10, step: 1 },
  rulerDimOpacity: { min: 0, max: 1, step: 0.05 },
  autoScrollSpeed: autoScrollLimits,
  rsvpWpm: rsvpLimits,
  rsvpFontSize: { min: 2, max: 6, step: 0.25 },
  rsvpPunctuationPause: { min: 0, max: 200, step: 20 },
  pdfZoom: { min: 0.5, max: 3, step: 0.25 },
  customBackgroundOpacity: { min: 0.05, max: 1, step: 0.05 },
} as const

export const defaultReaderPreferences: ReaderPreferences = {
  version: 1,
  fontFamily: 'sans',
  fontSize: 17,
  fontWeight: 400,
  overrideBookFont: true,
  letterSpacing: 0,
  lineHeight: 1.9,
  pageWidth: 720,
  horizontalInset: 24,
  verticalInset: 0,
  paragraphSpacing: 0.8,
  firstLineIndent: 0,
  wordSpacing: 0,
  textAlign: 'left',
  readerFlow: 'paginated',
  cjkWrapOptimize: true,
  hideScrollbar: false,
  autoNextChapter: true,
  autoScrollSpeed: 1,
  rsvpWpm: 300,
  rsvpFontSize: 3.5,
  rsvpPunctuationPause: 80,
  autoHideCursor: false,
  reverseWheel: false,
  copyWithCitation: false,
  stickyChapterTitle: true,
  readingRuler: false,
  rulerFocusLines: 1,
  rulerDimOpacity: 0.2,
  rulerDimStickyTitle: true,
  rulerTransitionEnabled: true,
  paletteId: defaultReaderPaletteId,
  paletteMode: 'follow',
  chromePinned: true,
  pdfZoom: 1,
  pdfRotation: 0,
  customBackgroundEnabled: false,
  customBackgroundColor: defaultCustomBackgroundColor,
  customBackgroundOpacity: 1,
  inheritAppearanceBackground: true,
  selectionActions: [...defaultSelectionActions],
}

const STORAGE_KEY = SettingsKeys.readerPreferences

function clamp(value: number, min: number, max: number): number {
  if (!Number.isFinite(value)) return min
  return Math.min(max, Math.max(min, value))
}

function round(value: number, step: number): number {
  return Number((Math.round(value / step) * step).toFixed(2))
}

function isFontFamily(value: unknown): value is ReaderFontFamily {
  return value === 'sans' || value === 'serif' || value === 'mono'
}

function isFontWeight(value: unknown): value is ReaderFontWeight {
  return value === 400 || value === 500 || value === 600
}

function isPaletteMode(value: unknown): value is ReaderPaletteMode {
  return value === 'follow' || value === 'light' || value === 'dark'
}

function isTextAlign(value: unknown): value is ReaderTextAlign {
  return value === 'left' || value === 'justify'
}

function isReaderFlow(value: unknown): value is ReaderFlow {
  return value === 'paginated' || value === 'scrolled'
}

function normalizePdfRotation(value: unknown): number {
  if (typeof value !== 'number' || !Number.isFinite(value)) return 0
  const normalized = (((Math.round(value / 90) * 90) % 360) + 360) % 360
  return normalized
}

export function normalizeReaderPreferences(raw: unknown): ReaderPreferences {
  const source = raw && typeof raw === 'object' ? (raw as Record<string, unknown>) : {}
  const paletteId =
    typeof source.paletteId === 'string' &&
    readerPalettes.some((palette) => palette.id === source.paletteId)
      ? source.paletteId
      : defaultReaderPreferences.paletteId

  return {
    version: 1,
    fontFamily: isFontFamily(source.fontFamily)
      ? source.fontFamily
      : defaultReaderPreferences.fontFamily,
    fontWeight: isFontWeight(source.fontWeight)
      ? source.fontWeight
      : defaultReaderPreferences.fontWeight,
    overrideBookFont:
      typeof source.overrideBookFont === 'boolean'
        ? source.overrideBookFont
        : defaultReaderPreferences.overrideBookFont,
    fontSize: round(
      clamp(
        typeof source.fontSize === 'number' ? source.fontSize : defaultReaderPreferences.fontSize,
        readerPreferenceLimits.fontSize.min,
        readerPreferenceLimits.fontSize.max,
      ),
      readerPreferenceLimits.fontSize.step,
    ),
    letterSpacing: round(
      clamp(
        typeof source.letterSpacing === 'number'
          ? source.letterSpacing
          : defaultReaderPreferences.letterSpacing,
        readerPreferenceLimits.letterSpacing.min,
        readerPreferenceLimits.letterSpacing.max,
      ),
      readerPreferenceLimits.letterSpacing.step,
    ),
    lineHeight: round(
      clamp(
        typeof source.lineHeight === 'number'
          ? source.lineHeight
          : defaultReaderPreferences.lineHeight,
        readerPreferenceLimits.lineHeight.min,
        readerPreferenceLimits.lineHeight.max,
      ),
      readerPreferenceLimits.lineHeight.step,
    ),
    pageWidth: round(
      clamp(
        typeof source.pageWidth === 'number'
          ? source.pageWidth
          : defaultReaderPreferences.pageWidth,
        readerPreferenceLimits.pageWidth.min,
        readerPreferenceLimits.pageWidth.max,
      ),
      readerPreferenceLimits.pageWidth.step,
    ),
    horizontalInset: round(
      clamp(
        typeof source.horizontalInset === 'number'
          ? source.horizontalInset
          : defaultReaderPreferences.horizontalInset,
        readerPreferenceLimits.horizontalInset.min,
        readerPreferenceLimits.horizontalInset.max,
      ),
      readerPreferenceLimits.horizontalInset.step,
    ),
    verticalInset: round(
      clamp(
        typeof source.verticalInset === 'number'
          ? source.verticalInset
          : defaultReaderPreferences.verticalInset,
        readerPreferenceLimits.verticalInset.min,
        readerPreferenceLimits.verticalInset.max,
      ),
      readerPreferenceLimits.verticalInset.step,
    ),
    paragraphSpacing: round(
      clamp(
        typeof source.paragraphSpacing === 'number'
          ? source.paragraphSpacing
          : defaultReaderPreferences.paragraphSpacing,
        readerPreferenceLimits.paragraphSpacing.min,
        readerPreferenceLimits.paragraphSpacing.max,
      ),
      readerPreferenceLimits.paragraphSpacing.step,
    ),
    firstLineIndent: round(
      clamp(
        typeof source.firstLineIndent === 'number'
          ? source.firstLineIndent
          : defaultReaderPreferences.firstLineIndent,
        readerPreferenceLimits.firstLineIndent.min,
        readerPreferenceLimits.firstLineIndent.max,
      ),
      readerPreferenceLimits.firstLineIndent.step,
    ),
    wordSpacing: round(
      clamp(
        typeof source.wordSpacing === 'number'
          ? source.wordSpacing
          : defaultReaderPreferences.wordSpacing,
        readerPreferenceLimits.wordSpacing.min,
        readerPreferenceLimits.wordSpacing.max,
      ),
      readerPreferenceLimits.wordSpacing.step,
    ),
    textAlign: isTextAlign(source.textAlign)
      ? source.textAlign
      : defaultReaderPreferences.textAlign,
    readerFlow: isReaderFlow(source.readerFlow)
      ? source.readerFlow
      : defaultReaderPreferences.readerFlow,
    cjkWrapOptimize:
      typeof source.cjkWrapOptimize === 'boolean'
        ? source.cjkWrapOptimize
        : defaultReaderPreferences.cjkWrapOptimize,
    hideScrollbar:
      typeof source.hideScrollbar === 'boolean'
        ? source.hideScrollbar
        : defaultReaderPreferences.hideScrollbar,
    autoNextChapter:
      typeof source.autoNextChapter === 'boolean'
        ? source.autoNextChapter
        : defaultReaderPreferences.autoNextChapter,
    autoScrollSpeed: normalizeAutoScrollSpeed(source.autoScrollSpeed),
    rsvpWpm: normalizeRsvpWpm(source.rsvpWpm),
    rsvpFontSize: round(
      clamp(
        typeof source.rsvpFontSize === 'number'
          ? source.rsvpFontSize
          : defaultReaderPreferences.rsvpFontSize,
        readerPreferenceLimits.rsvpFontSize.min,
        readerPreferenceLimits.rsvpFontSize.max,
      ),
      readerPreferenceLimits.rsvpFontSize.step,
    ),
    rsvpPunctuationPause: round(
      clamp(
        typeof source.rsvpPunctuationPause === 'number'
          ? source.rsvpPunctuationPause
          : defaultReaderPreferences.rsvpPunctuationPause,
        readerPreferenceLimits.rsvpPunctuationPause.min,
        readerPreferenceLimits.rsvpPunctuationPause.max,
      ),
      readerPreferenceLimits.rsvpPunctuationPause.step,
    ),
    autoHideCursor:
      typeof source.autoHideCursor === 'boolean'
        ? source.autoHideCursor
        : defaultReaderPreferences.autoHideCursor,
    reverseWheel:
      typeof source.reverseWheel === 'boolean'
        ? source.reverseWheel
        : defaultReaderPreferences.reverseWheel,
    copyWithCitation:
      typeof source.copyWithCitation === 'boolean'
        ? source.copyWithCitation
        : defaultReaderPreferences.copyWithCitation,
    stickyChapterTitle:
      typeof source.stickyChapterTitle === 'boolean'
        ? source.stickyChapterTitle
        : defaultReaderPreferences.stickyChapterTitle,
    readingRuler:
      typeof source.readingRuler === 'boolean'
        ? source.readingRuler
        : defaultReaderPreferences.readingRuler,
    rulerFocusLines: round(
      clamp(
        typeof source.rulerFocusLines === 'number'
          ? source.rulerFocusLines
          : defaultReaderPreferences.rulerFocusLines,
        readerPreferenceLimits.rulerFocusLines.min,
        readerPreferenceLimits.rulerFocusLines.max,
      ),
      readerPreferenceLimits.rulerFocusLines.step,
    ),
    rulerDimOpacity: round(
      clamp(
        typeof source.rulerDimOpacity === 'number'
          ? source.rulerDimOpacity
          : defaultReaderPreferences.rulerDimOpacity,
        readerPreferenceLimits.rulerDimOpacity.min,
        readerPreferenceLimits.rulerDimOpacity.max,
      ),
      readerPreferenceLimits.rulerDimOpacity.step,
    ),
    rulerDimStickyTitle:
      typeof source.rulerDimStickyTitle === 'boolean'
        ? source.rulerDimStickyTitle
        : defaultReaderPreferences.rulerDimStickyTitle,
    rulerTransitionEnabled:
      typeof source.rulerTransitionEnabled === 'boolean'
        ? source.rulerTransitionEnabled
        : defaultReaderPreferences.rulerTransitionEnabled,
    paletteId,
    paletteMode: isPaletteMode(source.paletteMode)
      ? source.paletteMode
      : defaultReaderPreferences.paletteMode,
    chromePinned:
      typeof source.chromePinned === 'boolean'
        ? source.chromePinned
        : defaultReaderPreferences.chromePinned,
    pdfZoom: round(
      clamp(
        typeof source.pdfZoom === 'number' ? source.pdfZoom : defaultReaderPreferences.pdfZoom,
        readerPreferenceLimits.pdfZoom.min,
        readerPreferenceLimits.pdfZoom.max,
      ),
      readerPreferenceLimits.pdfZoom.step,
    ),
    pdfRotation: normalizePdfRotation(source.pdfRotation),
    customBackgroundEnabled:
      typeof source.customBackgroundEnabled === 'boolean'
        ? source.customBackgroundEnabled
        : defaultReaderPreferences.customBackgroundEnabled,
    customBackgroundColor: normalizeHexColor(
      source.customBackgroundColor,
      defaultReaderPreferences.customBackgroundColor,
    ),
    customBackgroundOpacity: round(
      clamp(
        typeof source.customBackgroundOpacity === 'number'
          ? source.customBackgroundOpacity
          : defaultReaderPreferences.customBackgroundOpacity,
        readerPreferenceLimits.customBackgroundOpacity.min,
        readerPreferenceLimits.customBackgroundOpacity.max,
      ),
      readerPreferenceLimits.customBackgroundOpacity.step,
    ),
    inheritAppearanceBackground:
      typeof source.inheritAppearanceBackground === 'boolean'
        ? source.inheritAppearanceBackground
        : defaultReaderPreferences.inheritAppearanceBackground,
    selectionActions: normalizeSelectionActions(source.selectionActions),
  }
}

export function loadReaderPreferences(): ReaderPreferences {
  try {
    const raw = getSetting(STORAGE_KEY)
    return raw ? normalizeReaderPreferences(JSON.parse(raw)) : { ...defaultReaderPreferences }
  } catch {
    return { ...defaultReaderPreferences }
  }
}

export function saveReaderPreferences(preferences: ReaderPreferences): void {
  try {
    setSetting(STORAGE_KEY, JSON.stringify(preferences))
  } catch {
    // 阅读偏好写入失败不阻断阅读。
  }
}

const preferences = ref<ReaderPreferences>(loadReaderPreferences())

export function useReaderPreferences() {
  function updatePreferences(patch: Partial<ReaderPreferences>): void {
    preferences.value = normalizeReaderPreferences({ ...preferences.value, ...patch })
    saveReaderPreferences(preferences.value)
  }

  function resetPreferences(): void {
    preferences.value = { ...defaultReaderPreferences }
    saveReaderPreferences(preferences.value)
  }

  return { preferences, updatePreferences, resetPreferences }
}
