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
  bookmarksCreate: 'bookmarks_create',
  bookmarksList: 'bookmarks_list',
  bookmarksDelete: 'bookmarks_delete',
  highlightsList: 'highlights_list',
  highlightsCreate: 'highlights_create',
  highlightsUpdate: 'highlights_update',
  highlightsDelete: 'highlights_delete',
  annotationsCreate: 'annotations_create',
  annotationsUpdate: 'annotations_update',
  annotationsDelete: 'annotations_delete',
  excerptsList: 'excerpts_list',
  excerptsCreate: 'excerpts_create',
  excerptsUpdateNote: 'excerpts_update_note',
  excerptsSetTags: 'excerpts_set_tags',
  excerptsDelete: 'excerpts_delete',
  tagsList: 'tags_list',
  readerGetProgress: 'reader_get_progress',
  readerSaveProgress: 'reader_save_progress',
  readerGetRecent: 'reader_get_recent',
  tasksList: 'tasks_list',
} as const

export type CommandName = (typeof Commands)[keyof typeof Commands]
