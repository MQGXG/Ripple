import { invoke } from '@tauri-apps/api/core'

/**
 * 统一 IPC 入口。业务代码不直接调用 invoke，便于未来替换或加日志。
 */
export function invokeCommand<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  return invoke<T>(command, args)
}

export interface IpcError {
  code?: string
  message: string
  details?: unknown
}

/**
 * Tauri command 返回的错误是 `{ code, message, details }` 普通对象，
 * 不是 Error 实例。统一提取，避免界面显示 `[object Object]`。
 */
export function toIpcError(cause: unknown): IpcError {
  if (cause && typeof cause === 'object') {
    const value = cause as Record<string, unknown>
    const message = typeof value.message === 'string' ? value.message : String(cause)

    return {
      code: typeof value.code === 'string' ? value.code : undefined,
      message,
      details: value.details,
    }
  }

  return { message: String(cause) }
}
