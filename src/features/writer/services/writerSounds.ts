import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { WriterSoundListSchema, WriterSoundSchema } from '@/services/ipc/schemas'
import type { WriterSound } from '@/types/app'

export async function listWriterSounds(): Promise<WriterSound[]> {
  const raw = await invokeCommand<unknown>(Commands.writerSoundsList)
  return WriterSoundListSchema.parse(raw)
}

export async function importWriterSound(
  sourcePath: string,
  name?: string,
): Promise<WriterSound> {
  const raw = await invokeCommand<unknown>(Commands.writerSoundsImport, {
    input: { sourcePath, name: name ?? null },
  })
  return WriterSoundSchema.parse(raw)
}

export async function deleteWriterSound(id: string): Promise<void> {
  await invokeCommand<void>(Commands.writerSoundsDelete, { id })
}
