import { recordReadingSession } from '@/features/stats/services/stats'
import type { TextChapter } from '../services/textReader'

type ReaderMode = 'epub' | 'text' | 'pdf' | null

interface ReaderStatsOptions {
  mode: { readonly value: ReaderMode }
  textViewer: { readonly value: HTMLElement | null }
  textChapters: { readonly value: TextChapter[] }
  textChapterIndex: { readonly value: number }
  pdfPage: () => number
  pdfPageCharacters: (pages: number) => number
}

/**
 * 阅读会话计时与上报。逻辑从 ReaderPage 原样抽出，保持每次上报间隔与统计口径不变。
 */
export function useReaderStats(options: ReaderStatsOptions) {
  const { mode, textViewer, textChapters, textChapterIndex, pdfPage, pdfPageCharacters } = options

  const session = {
    bookId: null as string | null,
    startedAt: 0,
    lastTick: 0,
    accumulatedMs: 0,
    charactersRead: 0,
    pagesRead: 0,
    lastTextOffset: 0,
    lastPdfPage: 1,
    timer: null as number | null,
  }

  function currentTextCharOffset(): number {
    if (mode.value !== 'text' || !textViewer.value) return 0

    const chapterStart = textChapters.value
      .slice(0, textChapterIndex.value)
      .reduce((sum, chapter) => sum + chapter.content.length, 0)
    const elements = [
      ...textViewer.value.querySelectorAll<HTMLElement>('[data-text-start]'),
    ]
    const scrollTop = textViewer.value.scrollTop
    const visible = elements.find(
      (element) => element.offsetTop + element.offsetHeight >= scrollTop,
    )

    if (!visible) return chapterStart

    return chapterStart + (Number(visible.dataset.textStart) || 0)
  }

  function collectMetrics() {
    if (mode.value === 'text') {
      const offset = currentTextCharOffset()

      if (offset > session.lastTextOffset) {
        session.charactersRead += offset - session.lastTextOffset
      }

      session.lastTextOffset = offset
      return
    }

    if (mode.value === 'pdf') {
      const page = pdfPage()

      if (page > session.lastPdfPage) {
        const pages = page - session.lastPdfPage
        session.pagesRead += pages
        session.charactersRead += pdfPageCharacters(pages)
      }

      session.lastPdfPage = page
    }
  }

  function flush() {
    if (!session.bookId) return

    const now = Date.now()

    if (document.visibilityState === 'visible') {
      session.accumulatedMs += Math.max(0, now - session.lastTick)
    }

    session.lastTick = now
    collectMetrics()

    const seconds = Math.floor(session.accumulatedMs / 1000)

    if (seconds >= 5) {
      const bookId = session.bookId
      const startedAt = new Date(session.startedAt).toISOString()
      const endedAt = new Date(now).toISOString()
      const charactersRead = session.charactersRead
      const pagesRead = session.pagesRead

      session.startedAt = now
      session.accumulatedMs = 0
      session.charactersRead = 0
      session.pagesRead = 0

      void recordReadingSession({
        bookId,
        startedAt,
        endedAt,
        durationSeconds: seconds,
        charactersRead,
        pagesRead,
      }).catch(() => {
        // 统计失败不阻断阅读。
      })
    }
  }

  function stop() {
    if (session.bookId) {
      flush()
    }

    session.bookId = null
    session.accumulatedMs = 0

    if (session.timer !== null) {
      window.clearInterval(session.timer)
      session.timer = null
    }
  }

  function begin(bookId: string) {
    stop()
    const now = Date.now()
    session.bookId = bookId
    session.startedAt = now
    session.lastTick = now
    session.accumulatedMs = 0
    session.charactersRead = 0
    session.pagesRead = 0
    session.lastTextOffset = currentTextCharOffset()
    session.lastPdfPage = pdfPage()
    session.timer = window.setInterval(flush, 120_000)
  }

  function onVisibilityChange() {
    if (document.visibilityState === 'hidden') {
      flush()
    } else {
      session.lastTick = Date.now()
    }
  }

  return { begin, flush, stop, onVisibilityChange }
}
