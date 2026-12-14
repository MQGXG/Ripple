import { getCurrentWebview } from '@tauri-apps/api/webview'
import type { UnlistenFn } from './events'

export interface FileDropPoint {
  x: number
  y: number
}

export interface FileDropEvent {
  type: 'enter' | 'over' | 'drop' | 'leave'
  paths: string[]
  /** 相对 WebView 左上角的 CSS 像素坐标；leave 时为 null。 */
  position: FileDropPoint | null
}

function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

/**
 * 桌面端原生文件拖放事件：统一把 Tauri 的物理像素坐标换算为 CSS 像素。
 * 浏览器调试模式下返回空清理函数，便于 `pnpm dev` 正常运行。
 */
export async function onFileDrop(
  handler: (event: FileDropEvent) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) return () => {}

  return getCurrentWebview().onDragDropEvent((event) => {
    const payload = event.payload

    if (payload.type === 'leave') {
      handler({ type: 'leave', paths: [], position: null })
      return
    }

    const ratio = window.devicePixelRatio || 1
    handler({
      type: payload.type,
      paths: payload.type === 'enter' || payload.type === 'drop' ? payload.paths : [],
      position: {
        x: payload.position.x / ratio,
        y: payload.position.y / ratio,
      },
    })
  })
}
