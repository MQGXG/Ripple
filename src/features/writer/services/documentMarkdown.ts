import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import {
  MarkdownExportResultSchema,
  MarkdownFileSchema,
  MarkdownFolderExportResultSchema,
} from '@/services/ipc/schemas'
import type {
  MarkdownExportResult,
  MarkdownFile,
  MarkdownFolderExportResult,
} from '@/types/app'

export async function readMarkdownFile(path: string): Promise<MarkdownFile> {
  const raw = await invokeCommand<unknown>(Commands.documentsReadMarkdown, { path })
  return MarkdownFileSchema.parse(raw)
}

export async function readTextFile(path: string): Promise<MarkdownFile> {
  const raw = await invokeCommand<unknown>(Commands.documentsReadText, { path })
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

export async function exportTextFile(
  path: string,
  text: string,
): Promise<MarkdownExportResult> {
  const raw = await invokeCommand<unknown>(Commands.documentsExportText, {
    input: { path, text },
  })

  return MarkdownExportResultSchema.parse(raw)
}

export interface MarkdownFolderFileDraft {
  filename: string
  markdown: string
}

export async function exportMarkdownFolder(input: {
  directory: string
  folderName: string
  files: MarkdownFolderFileDraft[]
}): Promise<MarkdownFolderExportResult> {
  const raw = await invokeCommand<unknown>(Commands.documentsExportMarkdownFolder, {
    input,
  })

  return MarkdownFolderExportResultSchema.parse(raw)
}
