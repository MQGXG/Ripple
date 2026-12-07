import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { MarkdownExportResultSchema, MarkdownFileSchema } from '@/services/ipc/schemas'
import type { MarkdownExportResult, MarkdownFile } from '@/types/app'

export async function readMarkdownFile(path: string): Promise<MarkdownFile> {
  const raw = await invokeCommand<unknown>(Commands.documentsReadMarkdown, { path })
  return MarkdownFileSchema.parse(raw)
}

export async function exportMarkdownFile(
  path: string,
  markdown: string,
): Promise<MarkdownExportResult> {
  const raw = await invokeCommand<unknown>(Commands.documentsExportMarkdown, {
    input: { path, markdown },
  })

  return MarkdownExportResultSchema.parse(raw)
}
