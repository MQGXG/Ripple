import type {
  MarkdownExportResult,
  MemoDocxExport,
  MemoEpubExport,
  MemoFileImport,
} from '@/types/app'

import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import {
  MemoDocxExportSchema,
  MemoEpubExportSchema,
  MemoFileImportSchema,
} from '@/services/ipc/schemas'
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
export type MemoExportFormat = MemoFileFormat | 'docx' | 'epub'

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
 * 读取 md / txt / docx 并转换为备忘录内容。
 * 标题取自文件名或 DOCX 元数据，正文保持文件原样，避免把文件名与首个标题重复写入正文。
 */
export async function prepareMemoImport(path: string): Promise<PreparedMemoImport> {
  if (isDocxPath(path)) {
    const parsed = await parseMemoFile(path)
    const converted = parseMarkdownToDocument(parsed.markdown)

    return {
      title: parsed.title,
      contentJson: converted.contentJson,
      warnings: [...parsed.warnings, ...converted.warnings],
    }
  }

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

export function memoExportFilename(title: string, format: MemoExportFormat): string {
  const base = title.replace(/[\\/:*?"<>|]/g, '_').trim() || DEFAULT_MEMO_TITLE
  return `${base}.${format}`
}

/** 通过 Rust 解析 DOCX / EPUB；正文以 Markdown 返回，再交给编辑器转换。 */
export async function parseMemoFile(path: string): Promise<MemoFileImport> {
  const raw = await invokeCommand<unknown>(Commands.memosParseFile, {
    input: { path },
  })

  return MemoFileImportSchema.parse(raw)
}

/** 直接把备忘录导出为 DOCX，正文由 Rust 从数据库读取。 */
export async function exportMemoDocx(
  memoId: string,
  path: string,
): Promise<MemoDocxExport> {
  const raw = await invokeCommand<unknown>(Commands.memosExportDocx, {
    input: { id: memoId, path },
  })

  return MemoDocxExportSchema.parse(raw)
}

/** 直接把备忘录导出为 EPUB，正文由 Rust 从数据库读取。 */
export async function exportMemoEpub(
  memoId: string,
  path: string,
): Promise<MemoEpubExport> {
  const raw = await invokeCommand<unknown>(Commands.memosExportEpub, {
    input: { id: memoId, path },
  })

  return MemoEpubExportSchema.parse(raw)
}

function isDocxPath(path: string): boolean {
  return /\.docx$/i.test(path)
}

function isMarkdownPath(path: string): boolean {
  return /\.(md|markdown)$/i.test(path)
}

function titleFromFilename(filename: string): string {
  const base = filename.replace(/\.(md|markdown|txt)$/i, '').trim()
  const title = base || DEFAULT_MEMO_TITLE
  return [...title].slice(0, MAX_TITLE_CHARS).join('')
}
