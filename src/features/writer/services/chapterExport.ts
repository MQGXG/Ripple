import type { DocxExportResult, MarkdownExportResult } from '@/types/app'

import { getDocument } from './documents'
import { exportDocx, type ExportDocxInput } from './documentDocx'
import { exportMarkdownFile, exportTextFile } from './documentMarkdown'
import { serializeDocumentToMarkdown } from './editor/markdownConversion'

export type ChapterExportFormat = 'txt' | 'md' | 'docx'
export type ChapterTextExportFormat = 'txt' | 'md'

export interface PreparedChapterExport {
  content: string
  warnings: string[]
}

/**
 * 读取章节并生成导出内容。
 * 文件名与路径由写作页的 `useChapterExport` 负责，便于先提示 Markdown 降级 warning 再选择保存位置。
 */
export async function prepareChapterExport(
  documentId: string,
  format: ChapterTextExportFormat,
): Promise<PreparedChapterExport> {
  const document = await getDocument(documentId)

  if (format === 'txt') {
    return { content: document.contentText, warnings: [] }
  }

  const serialized = serializeDocumentToMarkdown(document.contentJson)
  return { content: serialized.markdown, warnings: serialized.warnings }
}

export function writeChapterExport(
  path: string,
  format: ChapterTextExportFormat,
  content: string,
): Promise<MarkdownExportResult> {
  return format === 'txt' ? exportTextFile(path, content) : exportMarkdownFile(path, content)
}

/** DOCX 单章/多章导出共用同一个命令，正文由 Rust 读取。 */
export function exportChapterDocx(input: ExportDocxInput): Promise<DocxExportResult> {
  return exportDocx(input)
}
