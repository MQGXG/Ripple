/**
 * IPC 命令名集中登记。命令名与 Rust #[tauri::command] 函数保持一致。
 */
export const Commands = {
  systemGetAppInfo: 'system_get_app_info',
} as const

export type CommandName = (typeof Commands)[keyof typeof Commands]
