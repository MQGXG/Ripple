import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import type { TextChapter } from '@/features/reader/services/textReader'

const { record } = vi.hoisted(() => ({ record: vi.fn() }))

vi.mock('@/features/stats/services/stats', () => ({
  recordReadingSession: record,
}))

import { useReaderStats } from '@/features/reader/composables/useReaderStats'

function paragraph(start: number, top: number, height: number): HTMLElement {
  const element = document.createElement('p')
  element.dataset.textStart = String(start)
  Object.defineProperty(element, 'offsetTop', { value: top })
  Object.defineProperty(element, 'offsetHeight', { value: height })

  return element
}

function textViewer(): HTMLDivElement {
  const viewer = document.createElement('div')
  viewer.append(paragraph(0, 0, 100), paragraph(50, 100, 100))

  return viewer
}

describe('useReaderStats', () => {
  beforeEach(() => {
    vi.useFakeTimers()
    vi.setSystemTime(new Date('2026-01-01T00:00:00Z'))
    record.mockReset()
    record.mockResolvedValue(undefined)
  })

  afterEach(() => {
    vi.useRealTimers()
  })

  it('reports text characters read since the session started', async () => {
    const viewer = textViewer()
    viewer.scrollTop = 0

    const stats = useReaderStats({
      mode: ref<'epub' | 'text' | 'pdf' | null>('text'),
      textViewer: ref(viewer),
      textChapters: ref<TextChapter[]>([]),
      textChapterIndex: ref(0),
      pdfPage: () => 1,
      pdfPageCharacters: () => 0,
    })

    stats.begin('book-1')
    viewer.scrollTop = 150

    vi.advanceTimersByTime(6000)
    stats.flush()

    expect(record).toHaveBeenCalledWith({
      bookId: 'book-1',
      startedAt: '2026-01-01T00:00:00.000Z',
      endedAt: '2026-01-01T00:00:06.000Z',
      durationSeconds: 6,
      charactersRead: 50,
      pagesRead: 0,
    })

    stats.stop()
  })

  it('reports pdf pages and estimated characters', () => {
    let page = 1

    const stats = useReaderStats({
      mode: ref<'epub' | 'text' | 'pdf' | null>('pdf'),
      textViewer: ref(null),
      textChapters: ref<TextChapter[]>([]),
      textChapterIndex: ref(0),
      pdfPage: () => page,
      pdfPageCharacters: (pages) => pages * 100,
    })

    stats.begin('book-2')
    page = 3

    vi.advanceTimersByTime(6000)
    stats.flush()

    expect(record).toHaveBeenCalledWith(
      expect.objectContaining({
        bookId: 'book-2',
        durationSeconds: 6,
        charactersRead: 200,
        pagesRead: 2,
      }),
    )

    stats.stop()
  })

  it('does not report when less than five seconds accumulated', () => {
    const stats = useReaderStats({
      mode: ref<'epub' | 'text' | 'pdf' | null>('text'),
      textViewer: ref(null),
      textChapters: ref<TextChapter[]>([]),
      textChapterIndex: ref(0),
      pdfPage: () => 1,
      pdfPageCharacters: () => 0,
    })

    stats.begin('book-3')
    vi.advanceTimersByTime(3000)
    stats.flush()

    expect(record).not.toHaveBeenCalled()

    stats.stop()
  })
})
