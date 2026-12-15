import { ref } from 'vue'

export type DeskLayout = 'grid' | 'list'

const LAYOUT_KEY = 'ripple.writer.desk.layout'

function loadLayout(): DeskLayout {
  try {
    return localStorage.getItem(LAYOUT_KEY) === 'list' ? 'list' : 'grid'
  } catch {
    return 'grid'
  }
}

/** 码字台与作品排序页共用的网格 / 列表视图偏好。 */
export function useDeskLayout() {
  const layout = ref<DeskLayout>(loadLayout())

  function setLayout(next: DeskLayout): void {
    if (layout.value === next) return
    layout.value = next
    try {
      localStorage.setItem(LAYOUT_KEY, next)
    } catch {
      // 本地存储不可用时只影响本次会话记忆。
    }
  }

  return { layout, setLayout }
}
