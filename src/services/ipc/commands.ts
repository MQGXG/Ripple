/**
 * IPC 命令名集中登记。命令名与 Rust #[tauri::command] 函数保持一致。
 */
export const Commands = {
  systemGetAppInfo: 'system_get_app_info',
  systemGetStorageInfo: 'system_get_storage_info',
  booksList: 'books_list',
  booksImport: 'books_import',
  booksGet: 'books_get',
  booksGetChapters: 'books_get_chapters',
  booksGetFiles: 'books_get_files',
  booksUpdate: 'books_update',
  booksDelete: 'books_delete',
  readerGetProgress: 'reader_get_progress',
  readerSaveProgress: 'reader_save_progress',
  tasksList: 'tasks_list',
} as const

export type CommandName = (typeof Commands)[keyof typeof Commands]
