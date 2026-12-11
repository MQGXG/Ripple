import type { WriterImportCommitChapter, WriterImportPreview } from '@/types/app'

import { parseMarkdownToDocument } from './editor/markdownConversion'
import { plainTextToDocument } from './plainText'

export class WriterImportCancelledError extends Error {
  constructor() {
    super('导入已取消')
    this.name = 'WriterImportCancelledError'
  }
}

export interface ConvertWriterImportOptions {
  onProgress?: (completed: number, total: number) => void
  isCancelled?: () => boolean
}

export async function convertWriterImportChapters(
  preview: WriterImportPreview,
  options: ConvertWriterImportOptions = {},
): Promise<{
  chapters: WriterImportCommitChapter[]
  warnings: string[]
}> {
  const warnings = [...preview.warnings]
  const chapters: WriterImportCommitChapter[] = []
  const total = preview.chapters.length

  options.onProgress?.(0, total)

  for (let index = 0; index < preview.chapters.length; index += 1) {
    if (options.isCancelled?.()) {
      throw new WriterImportCancelledError()
    }

    const chapter = preview.chapters[index]!

    if (preview.format === 'markdown') {
      const parsed = parseMarkdownToDocument(chapter.text)
      warnings.push(...parsed.warnings)
      chapters.push({
        title: chapter.title,
        contentJson: parsed.contentJson,
        volumeTitle: chapter.volumeTitle ?? null,
      })
    } else {
      chapters.push({
        title: chapter.title,
        contentJson: plainTextToDocument(chapter.text),
        volumeTitle: chapter.volumeTitle ?? null,
      })
    }

    options.onProgress?.(index + 1, total)

    if ((index + 1) % 10 === 0 || index + 1 === total) {
      await new Promise<void>((resolve) => setTimeout(resolve, 0))
    }
  }

  return { chapters, warnings }
}
