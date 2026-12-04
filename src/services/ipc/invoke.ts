import { invoke } from '@tauri-apps/api/core'

/**
 * 统一 IPC 入口。业务代码不直接调用 invoke，便于未来替换或加日志。
 */
export function invokeCommand<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  return invoke<T>(command, args)
}
