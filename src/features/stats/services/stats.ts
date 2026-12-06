import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { ReadingStatsSchema } from '@/services/ipc/schemas'
import type { ReadingStats } from '@/types/app'

export interface ReadingSessionInput {
  bookId: string
  startedAt: string
  endedAt: string
  durationSeconds: number
  charactersRead?: number
  pagesRead?: number
}

export async function recordReadingSession(input: ReadingSessionInput): Promise<void> {
  await invokeCommand<void>(Commands.readingSessionRecord, { input })
}

export async function getReadingStats(): Promise<ReadingStats> {
  const raw = await invokeCommand<unknown>(Commands.readingStatsGet)

  return ReadingStatsSchema.parse(raw)
}
