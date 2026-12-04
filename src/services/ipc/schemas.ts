import { z } from 'zod'

export const AppInfoSchema = z.object({
  name: z.string(),
  version: z.string(),
})

export const StorageInfoSchema = z.object({
  databasePath: z.string(),
  databaseSizeBytes: z.number().int().nonnegative(),
  libraryRoot: z.string(),
  booksDir: z.string(),
  attachmentsDir: z.string(),
  coversDir: z.string(),
  cacheDir: z.string(),
  backupsDir: z.string(),
  bookCount: z.number().int().nonnegative(),
})

export const BookSummarySchema = z.object({
  id: z.string(),
  title: z.string(),
  format: z.string(),
  updatedAt: z.string(),
  isFavorite: z.boolean(),
})

export const BookSummaryListSchema = z.array(BookSummarySchema)

export const TaskStatusSchema = z.enum([
  'pending',
  'running',
  'completed',
  'failed',
  'cancelled',
])

export const TaskSnapshotSchema = z.object({
  id: z.string(),
  kind: z.string(),
  status: TaskStatusSchema,
  processed: z.number().int().nonnegative(),
  total: z.number().int().nonnegative().nullable(),
  message: z.string().nullable(),
})

export const TaskSnapshotListSchema = z.array(TaskSnapshotSchema)
