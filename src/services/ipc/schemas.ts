import { z } from 'zod'

export const AppInfoSchema = z.object({
  name: z.string(),
  version: z.string(),
})

export const StorageInfoSchema = z.object({
  databasePath: z.string(),
  databaseSizeBytes: z.number().int().nonnegative(),
})

export const BookSummarySchema = z.object({
  id: z.string(),
  title: z.string(),
  format: z.string(),
  updatedAt: z.string(),
})

export const BookSummaryListSchema = z.array(BookSummarySchema)
