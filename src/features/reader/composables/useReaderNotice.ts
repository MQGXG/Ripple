import { ref } from 'vue'

/**
 * 阅读器底部提示条。只负责短暂展示，不承载业务状态。
 */
export function useReaderNotice(duration = 1800) {
  const notice = ref<string | null>(null)
  let timer: number | null = null

  function showNotice(message: string): void {
    notice.value = message

    if (timer !== null) {
      window.clearTimeout(timer)
    }

    timer = window.setTimeout(() => {
      notice.value = null
      timer = null
    }, duration)
  }

  function cleanup(): void {
    if (timer !== null) {
      window.clearTimeout(timer)
      timer = null
    }
    notice.value = null
  }

  return { notice, showNotice, cleanup }
}
