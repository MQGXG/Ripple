import { recordWritingSession } from '@/features/stats/services/stats'

const FLUSH_INTERVAL_MS = 60_000
const MIN_SESSION_SECONDS = 5
const IDLE_GAP_MS = 120_000

/**
 * 写作会话计时与上报。
 *
 * 时长只在有实际输入时累计；隐藏窗口和超过 2 分钟的空档不计入。
 * 字数按两次上报之间的净新增计算，删除内容不产生负数字数。
 */
export function useWriterSessionStats() {
  const session = {
    documentId: null as string | null,
    startedAt: 0,
    lastTick: 0,
    accumulatedMs: 0,
    baseWordCount: 0,
    latestWordCount: 0,
    timer: null as number | null,
  }

  function flush() {
    if (!session.documentId) return

    const now = Date.now()
    const seconds = Math.floor(session.accumulatedMs / 1000)
    const charactersWritten = Math.max(0, session.latestWordCount - session.baseWordCount)

    session.lastTick = now

    if (seconds < MIN_SESSION_SECONDS || charactersWritten <= 0) return

    const documentId = session.documentId
    const startedAt = new Date(session.startedAt).toISOString()
    const endedAt = new Date(now).toISOString()

    session.startedAt = now
    session.accumulatedMs = 0
    session.baseWordCount = session.latestWordCount

    void recordWritingSession({
      documentId,
      startedAt,
      endedAt,
      durationSeconds: seconds,
      charactersWritten,
    }).catch(() => {
      // 统计失败不阻断写作。
    })
  }

  function stop() {
    flush()
    session.documentId = null
    session.accumulatedMs = 0

    if (session.timer !== null) {
      window.clearInterval(session.timer)
      session.timer = null
    }
  }

  function begin(documentId: string, wordCount: number) {
    stop()

    const now = Date.now()
    session.documentId = documentId
    session.startedAt = now
    session.lastTick = now
    session.accumulatedMs = 0
    session.baseWordCount = wordCount
    session.latestWordCount = wordCount
    session.timer = window.setInterval(flush, FLUSH_INTERVAL_MS)
  }

  function setWordCount(wordCount: number) {
    if (!session.documentId) return

    const now = Date.now()
    const gap = now - session.lastTick

    if (document.visibilityState === 'visible' && gap >= 0 && gap <= IDLE_GAP_MS) {
      session.accumulatedMs += gap
    }

    session.lastTick = now
    session.latestWordCount = wordCount
  }

  function onVisibilityChange() {
    if (document.visibilityState === 'hidden') {
      flush()
    } else {
      session.lastTick = Date.now()
    }
  }

  return { begin, stop, flush, setWordCount, onVisibilityChange }
}
