export interface RsvpWord {
  text: string
  start: number
  end: number
  pivot: number
}

export const rsvpLimits = {
  min: 100,
  max: 1200,
  step: 25,
}

export function normalizeRsvpWpm(value: unknown): number {
  if (typeof value !== 'number' || !Number.isFinite(value)) return 300

  const clamped = Math.min(rsvpLimits.max, Math.max(rsvpLimits.min, value))

  return Math.round(clamped / rsvpLimits.step) * rsvpLimits.step
}

interface RsvpSegment {
  segment: string
  index: number
}

interface RsvpSegmenter {
  segment(input: string): Iterable<RsvpSegment>
}

type RsvpSegmenterConstructor = new (
  locale?: string,
  options?: { granularity: 'word' | 'grapheme' | 'sentence' },
) => RsvpSegmenter

const WORD_PATTERN = /[\u3400-\u9fff]|[A-Za-z0-9]+(?:['’-][A-Za-z0-9]+)*/gu
const HAS_WORD = /[\p{L}\p{N}]/u
const HAN_ONLY = /^[\u3400-\u9fff]+$/

function pivotIndex(value: string): number {
  if (HAN_ONLY.test(value)) return 0

  const length = Array.from(value).length

  return Math.min(length - 1, Math.max(0, Math.floor(length * 0.35)))
}

/**
 * 把正文拆成快读词。
 * 中文优先使用 Intl.Segmenter 做词级切分；不可用时退回逐字 / 英文单词。
 */
export function splitRsvpWords(text: string): RsvpWord[] {
  if (!text) return []

  const words: RsvpWord[] = []
  const Segmenter = (Intl as unknown as { Segmenter?: RsvpSegmenterConstructor }).Segmenter

  if (Segmenter) {
    const segmenter = new Segmenter('zh', { granularity: 'word' })

    for (const segment of segmenter.segment(text)) {
      const value = segment.segment

      if (!HAS_WORD.test(value)) continue

      words.push({
        text: value,
        start: segment.index,
        end: segment.index + value.length,
        pivot: pivotIndex(value),
      })
    }

    return words
  }

  for (const match of text.matchAll(WORD_PATTERN)) {
    const value = match[0]
    const start = match.index ?? 0

    words.push({
      text: value,
      start,
      end: start + value.length,
      pivot: pivotIndex(value),
    })
  }

  return words
}

/** 单个词的基础时长：WPM + 标点停顿 + 长词补偿。 */
export function rsvpWordDuration(
  word: RsvpWord,
  wpm: number,
  punctuationPauseMs = 80,
): number {
  const safeWpm = Math.max(rsvpLimits.min, wpm)
  const pause = Math.max(0, punctuationPauseMs)
  let duration = 60000 / safeWpm

  if (/[。！？!?.;；]$/.test(word.text)) duration += pause
  else if (/[，,、：:]$/.test(word.text)) duration += Math.round(pause / 2)

  const length = Array.from(word.text.replace(/\s/g, '')).length

  if (length >= 8) duration += 40

  return Math.round(duration)
}
