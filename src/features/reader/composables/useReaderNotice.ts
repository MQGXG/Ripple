import { computed } from 'vue'

import { noticeFor, notify, type NoticeKind } from '@/composables/useNotice'

const READER_NOTICE_KEY = 'reader'

export type ReaderNoticeFn = (message: string, kind?: NoticeKind) => void

/**
 * 阅读器提示条。复用全局提示队列，阅读页只额外决定显示位置与时长，
 * 不再维护自己的定时器。
 */
export function useReaderNotice(duration = 1800) {
  const notice = computed(() => noticeFor(READER_NOTICE_KEY)?.message ?? null)

  function showNotice(message: string, kind: NoticeKind = 'info'): void {
    if (kind === 'error') {
      notify.error(message, { key: READER_NOTICE_KEY })
      return
    }

    notify[kind](message, { duration, key: READER_NOTICE_KEY })
  }

  function cleanup(): void {
    notify.dismissByKey(READER_NOTICE_KEY)
  }

  return { notice, showNotice, cleanup }
}
