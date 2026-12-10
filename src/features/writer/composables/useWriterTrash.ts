import { ref } from 'vue'

import type { TrashScope } from '@/features/writer/components/WriterTrashDialog.vue'

export interface WriterTrashOptions {
  /** 打开前落盘；返回 false 时取消打开。 */
  beforeOpen: () => Promise<boolean>
  /** 恢复或彻底删除后刷新对应模块。 */
  onRefresh: (scope: TrashScope) => void
}

/** 写作页统一回收站浮层的开关状态与变更回调。 */
export function useWriterTrash(options: WriterTrashOptions) {
  const open = ref(false)
  const scope = ref<TrashScope>('chapter')

  async function openTrash(next: TrashScope) {
    if (!(await options.beforeOpen())) return
    scope.value = next
    open.value = true
  }

  function close() {
    open.value = false
  }

  function onChanged(changed: TrashScope) {
    options.onRefresh(changed)
  }

  return { open, scope, openTrash, close, onChanged }
}
