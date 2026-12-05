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

export interface BookDetail {
  id: string
  title: string
  subtitle: string | null
  authors: string[]
  publisher: string | null
  publishedAt: string | null
  language: string | null
  description: string | null
  coverPath: string | null
  format: string
  isFavorite: boolean
  createdAt: string
  updatedAt: string
}

export interface BookUpdateInput {
  id: string
  title: string
  subtitle?: string | null
  authors?: string[]
  publisher?: string | null
  publishedAt?: string | null
  language?: string | null
  description?: string | null
  coverPath?: string | null
  isFavorite?: boolean
}

export interface BookImportResult {
  taskId: string
  book: BookDetail
}

export interface BookChapter {
  id: string
  bookId: string
  parentId: string | null
  title: string
  href: string | null
  orderIndex: number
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
