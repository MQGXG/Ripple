export interface AppInfo {
  name: string
  version: string
}

export interface StorageInfo {
  databasePath: string
  databaseSizeBytes: number
  libraryRoot: string
  booksDir: string
  attachmentsDir: string
  coversDir: string
  cacheDir: string
  backupsDir: string
  bookCount: number
}

export interface BookSummary {
  id: string
  title: string
  format: string
  updatedAt: string
  isFavorite: boolean
}

export type TaskStatus = 'pending' | 'running' | 'completed' | 'failed' | 'cancelled'

export interface TaskSnapshot {
  id: string
  kind: string
  status: TaskStatus
  processed: number
  total: number | null
  message: string | null
}
