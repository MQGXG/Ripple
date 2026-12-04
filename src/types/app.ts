export interface AppInfo {
  name: string
  version: string
}

export interface StorageInfo {
  databasePath: string
  databaseSizeBytes: number
}

export interface BookSummary {
  id: string
  title: string
  format: string
  updatedAt: string
}
