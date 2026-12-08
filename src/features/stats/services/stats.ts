import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { ReadingStatsSchema, WritingStatsSchema } from '@/services/ipc/schemas'
import type { ReadingStats, WritingStats } from '@/types/app'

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

export interface ReadingGoalInput {
  period: 'day' | 'week' | 'month'
  targetSeconds: number
}

export async function setReadingGoals(goals: ReadingGoalInput[]): Promise<void> {
  await invokeCommand<unknown>(Commands.readingGoalsSet, { input: { goals } })
}

export interface WritingSessionInput {
  documentId: string
  startedAt: string
  endedAt: string
  durationSeconds: number
  charactersWritten: number
}

export async function recordWritingSession(input: WritingSessionInput): Promise<void> {
  await invokeCommand<void>(Commands.writingSessionRecord, { input })
}

export async function getWritingStats(): Promise<WritingStats> {
  const raw = await invokeCommand<unknown>(Commands.writingStatsGet)

  return WritingStatsSchema.parse(raw)
}
