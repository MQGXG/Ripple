import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { ReadingProgressSchema } from '@/services/ipc/schemas'
import type { ReadingProgress } from '@/types/app'

export async function getReadingProgress(bookId: string): Promise<ReadingProgress | null> {
  const raw = await invokeCommand<unknown>(Commands.readerGetProgress, { bookId })

  if (raw === null || raw === undefined) {
    return null
  }

  return ReadingProgressSchema.parse(raw)
}

export async function saveReadingProgress(
  bookId: string,
  locatorJson: string,
  progressPercent: number,
): Promise<ReadingProgress> {
  const raw = await invokeCommand<unknown>(Commands.readerSaveProgress, {
    input: { bookId, locatorJson, progressPercent },
  })

  return ReadingProgressSchema.parse(raw)
}
