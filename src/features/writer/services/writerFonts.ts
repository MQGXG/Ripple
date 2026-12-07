import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { WriterFontListSchema, WriterFontSchema } from '@/services/ipc/schemas'
import type { WriterFont } from '@/types/app'

export async function listWriterFonts(): Promise<WriterFont[]> {
  const raw = await invokeCommand<unknown>(Commands.writerFontsList)
  return WriterFontListSchema.parse(raw)
}

export async function importWriterFont(
  sourcePath: string,
  name?: string,
): Promise<WriterFont> {
  const raw = await invokeCommand<unknown>(Commands.writerFontsImport, {
    input: { sourcePath, name: name ?? null },
  })
  return WriterFontSchema.parse(raw)
}

export async function deleteWriterFont(id: string): Promise<void> {
  await invokeCommand<void>(Commands.writerFontsDelete, { id })
}
