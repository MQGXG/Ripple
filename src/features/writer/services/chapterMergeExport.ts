import type { DocxExportResult, DocumentTreeItem, MarkdownExportResult } from '@/types/app'

import { exportDocx, type ExportDocxInput } from './documentDocx'
import { getDocument } from './documents'
import { exportMarkdownFile, exportTextFile } from './documentMarkdown'
import { serializeDocumentToMarkdown } from './editor/markdownConversion'

export type MergeChapterExportFormat = 'txt' | 'md' | 'docx'
export type MergeTextExportFormat = 'txt' | 'md'

export interface PreparedMergeChapterExport {
  content: string
  warnings: string[]
  chapters: number
}

/**
 * 按传入顺序读取选中章节，合并为一个文件。
 * 章节顺序由调用方按分卷与手动排序预先排好，避免导出顺序与目录不一致。
 */
export async function prepareMergeChapterExport(
  chapters: DocumentTreeItem[],
  format: MergeTextExportFormat,
): Promise<PreparedMergeChapterExport> {
  const parts: string[] = []
  const warnings: string[] = []

  for (const summary of chapters) {
    const document = await getDocument(summary.id)

    if (format === 'txt') {
      parts.push(document.title, '', document.contentText.trim(), '')
      continue
    }

    const converted = serializeDocumentToMarkdown(document.contentJson)

    for (const warning of converted.warnings) {
      warnings.push(`${document.title}：${warning}`)
    }

    parts.push(`## ${document.title}`, '', converted.markdown.trim(), '')
  }

  const content = `${parts.join('\n').trimEnd()}\n`

  return { content, warnings, chapters: chapters.length }
}

export function writeMergeChapterExport(
  path: string,
  format: MergeTextExportFormat,
  content: string,
): Promise<MarkdownExportResult> {
  return format === 'txt' ? exportTextFile(path, content) : exportMarkdownFile(path, content)
}

/** 多章合并为单个 DOCX，正文由 Rust 按顺序读取。 */
export function exportMergeChapterDocx(input: ExportDocxInput): Promise<DocxExportResult> {
  return exportDocx(input)
}
