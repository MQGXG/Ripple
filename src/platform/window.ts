import {
  PhysicalPosition,
  PhysicalSize,
  availableMonitors,
  getCurrentWindow,
} from '@tauri-apps/api/window'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import { WebviewWindow } from '@tauri-apps/api/webviewWindow'

/**
 * 桌面窗口与 WebView 平台入口。
 * 业务代码只从这里取窗口能力，便于未来替换平台实现。
 */
export {
  PhysicalPosition,
  PhysicalSize,
  availableMonitors,
  getCurrentWindow,
  getCurrentWebview,
  WebviewWindow,
}
