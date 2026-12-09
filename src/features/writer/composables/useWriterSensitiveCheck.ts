import { onBeforeUnmount, ref, watch, type Ref } from 'vue'

import { useWriterSensitiveWords } from '@/features/writer/composables/useWriterSensitiveWords'
import type { EditorAdapter } from '@/features/writer/services/editor/editorAdapter'

const CHECK_DELAY_MS = 300

/**
 * 写作页敏感词检测：词库来自本地设置，命中结果以 ProseMirror 装饰高亮。
 * 检测开关或词表变化时立即刷新，正文输入时按 300ms 节流。
 */
export function useWriterSensitiveCheck(editor: Ref<EditorAdapter | null>) {
  const words = useWriterSensitiveWords()
  const dialogOpen = ref(false)
  const count = ref(0)

  let timer: number | null = null

  function refresh(): void {
    if (!editor.value) {
      count.value = 0
      return
    }

    if (!words.settings.value.enabled) {
      editor.value.clearSensitiveHighlights()
      count.value = 0
      return
    }

    count.value = editor.value.setSensitiveHighlights(
      words.activeWords.value.map((item) => ({ word: item.word, label: item.label })),
      words.settings.value.highlightColor,
    )
  }

  function schedule(delay = CHECK_DELAY_MS): void {
    if (timer !== null) window.clearTimeout(timer)

    timer = window.setTimeout(() => {
      timer = null
      refresh()
    }, delay)
  }

  function openDialog(): void {
    dialogOpen.value = true
  }

  function closeDialog(): void {
    dialogOpen.value = false
  }

  watch(
    () =>
      `${words.settings.value.enabled}:${words.settings.value.highlightColor}:${words.activeWords.value
        .map((item) => item.word)
        .join('\u0001')}`,
    () => schedule(0),
  )

  onBeforeUnmount(() => {
    if (timer !== null) {
      window.clearTimeout(timer)
      timer = null
    }
  })

  return { words, dialogOpen, count, schedule, openDialog, closeDialog }
}
