import type { MarkdownExportResult } from '@/types/app'

import {
  exportMarkdownFile,
  exportTextFile,
  readMarkdownFile,
  readTextFile,
} from './documentMarkdown'
import {
  parseMarkdownToDocument,
  serializeDocumentToMarkdown,
} from './editor/markdownConversion'
import { getMemo } from './memos'
import { plainTextToDocument } from './plainText'

export type MemoFileFormat = 'md' | 'txt'

const DEFAULT_MEMO_TITLE = '无标题备忘录'
const MAX_TITLE_CHARS = 200

export interface PreparedMemoImport {
  title: string
  contentJson: Record<string, unknown>
  warnings: string[]
}

export interface PreparedMemoExport {
  content: string
  warnings: string[]
}

/**
 * 读取 md / txt 并转换为备忘录内容。
 * 标题取自文件名，正文保持文件原样，避免把文件名与首个标题重复写入正文。
 */
export async function prepareMemoImport(path: string): Promise<PreparedMemoImport> {
  if (isMarkdownPath(path)) {
    const file = await readMarkdownFile(path)
    const parsed = parseMarkdownToDocument(file.text)

    return {
      title: titleFromFilename(file.filename),
      contentJson: parsed.contentJson,
      warnings: parsed.warnings,
    }
  }

  const file = await readTextFile(path)
  return {
    title: titleFromFilename(file.filename),
    contentJson: plainTextToDocument(file.text),
    warnings: [],
  }
}

export async function prepareMemoExport(
  memoId: string,
  format: MemoFileFormat,
): Promise<PreparedMemoExport> {
  const memo = await getMemo(memoId)

  if (format === 'txt') {
    return { content: memo.contentText, warnings: [] }
  }

  const serialized = serializeDocumentToMarkdown(memo.contentJson)
  return { content: serialized.markdown, warnings: serialized.warnings }
}

export function writeMemoExport(
  path: string,
  format: MemoFileFormat,
  content: string,
): Promise<MarkdownExportResult> {
  return format === 'txt' ? exportTextFile(path, content) : exportMarkdownFile(path, content)
}

export function memoExportFilename(title: string, format: MemoFileFormat): string {
  const base = title.replace(/[\\/:*?"<>|]/g, '_').trim() || DEFAULT_MEMO_TITLE
  return `${base}.${format}`
}

function isMarkdownPath(path: string): boolean {
  return /\.(md|markdown)$/i.test(path)
}

function titleFromFilename(filename: string): string {
  const base = filename.replace(/\.(md|markdown|txt)$/i, '').trim()
  const title = base || DEFAULT_MEMO_TITLE
  return [...title].slice(0, MAX_TITLE_CHARS).join('')
}
