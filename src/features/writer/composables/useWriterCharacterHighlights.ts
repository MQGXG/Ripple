import { onBeforeUnmount, ref, watch, type Ref } from 'vue'

import { listCharacters } from '@/features/writer/services/characters'
import type { EditorAdapter } from '@/features/writer/services/editor/editorAdapter'
import { toIpcError, type IpcError } from '@/services/ipc/invoke'
import { defaultWriterCharacterColor } from '@/theme/writerColors'
import type { CharacterSummary } from '@/types/app'

const REFRESH_DELAY_MS = 180

/**
 * 写作页角色高亮：正文中的角色名与「参与识别」的别名按角色颜色标注。
 * 角色列表在作品维度加载一次，角色增删改后由面板通知刷新。
 */
export function useWriterCharacterHighlights(
  editor: Ref<EditorAdapter | null>,
  workId: () => string,
) {
  const characters = ref<CharacterSummary[]>([])
  const enabled = ref(true)
  const count = ref(0)
  const error = ref<IpcError | null>(null)

  let timer: number | null = null
  let requestId = 0

  async function load(): Promise<void> {
    const id = workId()
    if (!id) return

    const current = ++requestId

    try {
      const items = await listCharacters(id, 'active')
      if (current !== requestId) return
      characters.value = items
      error.value = null
      schedule(0)
    } catch (cause) {
      if (current !== requestId) return
      error.value = toIpcError(cause)
    }
  }

  function refresh(): void {
    if (!editor.value) {
      count.value = 0
      return
    }

    if (!enabled.value) {
      editor.value.clearCharacterHighlights()
      count.value = 0
      return
    }

    const entries = characters.value.map((character) => ({
      characterId: character.id,
      name: character.name,
      color: character.color || defaultWriterCharacterColor,
      words: [
        character.name,
        ...character.aliases.filter((alias) => alias.recognize).map((alias) => alias.name),
      ],
    }))

    count.value = editor.value.setCharacterHighlights(entries)
  }

  function schedule(delay = REFRESH_DELAY_MS): void {
    if (timer !== null) window.clearTimeout(timer)

    timer = window.setTimeout(() => {
      timer = null
      refresh()
    }, delay)
  }

  function setEnabled(value: boolean): void {
    enabled.value = value
    refresh()
  }

  watch(editor, () => schedule(0))

  onBeforeUnmount(() => {
    if (timer !== null) {
      window.clearTimeout(timer)
      timer = null
    }
  })

  return { characters, enabled, count, error, load, refresh, schedule, setEnabled }
}
