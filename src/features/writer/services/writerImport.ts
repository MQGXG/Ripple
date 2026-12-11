import type { WriterImportCommitChapter, WriterImportPreview } from '@/types/app'

import { parseMarkdownToDocument } from './editor/markdownConversion'
import { plainTextToDocument } from './plainText'

export function convertWriterImportChapters(preview: WriterImportPreview): {
  chapters: WriterImportCommitChapter[]
  warnings: string[]
} {
  const warnings = [...preview.warnings]
  const chapters = preview.chapters.map((chapter) => {
    if (preview.format === 'markdown') {
      const parsed = parseMarkdownToDocument(chapter.text)
      warnings.push(...parsed.warnings)
      return {
        title: chapter.title,
        contentJson: parsed.contentJson,
        volumeTitle: chapter.volumeTitle ?? null,
      }
    }

    return {
      title: chapter.title,
      contentJson: plainTextToDocument(chapter.text),
      volumeTitle: chapter.volumeTitle ?? null,
    }
  })

  return { chapters, warnings }
}
