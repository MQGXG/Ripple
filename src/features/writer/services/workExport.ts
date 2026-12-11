import { open as openDialog, save } from '@/platform/dialog'
import { listDocumentFolders } from '@/features/writer/services/documentFolders'
import {
  exportMarkdownFile,
  exportMarkdownFolder,
} from '@/features/writer/services/documentMarkdown'
import { exportDocx } from '@/features/writer/services/documentDocx'
import { exportEpub } from '@/features/writer/services/documentEpub'
import { getDocument, listDocumentTree } from '@/features/writer/services/documents'
import { serializeDocumentToMarkdown } from '@/features/writer/services/editor/markdownConversion'
import type { WriterWork } from '@/types/app'

export interface WorkExportResult {
  path: string
  chapters: number
  warnings: string[]
}

export interface WorkFolderExportResult {
  directory: string
  files: number
  warnings: string[]
}

const MAX_EXPORT_BYTES = 5 * 1024 * 1024
const MAX_FOLDER_BYTES = 200 * 1024 * 1024
const FOLDER_CHUNK_SIZE = 20

interface ChapterExport {
  title: string
  markdown: string
  warnings: string[]
  folderId: string | null
  sortOrder: number
  createdAt: string
}

export interface ChapterOrderKey {
  folderId: string | null
  sortOrder: number
  createdAt: string
}

/**
 * 章节导出顺序：先按文件夹顺序，再按作品内手动排序，最后用创建时间兜底。
 * 与写作页侧栏目录保持一致，避免导出顺序和用户看到的顺序不同。
 */
export function compareChapterOrder(
  a: ChapterOrderKey,
  b: ChapterOrderKey,
  folderOrder: Map<string, number>,
): number {
  const folderA = a.folderId ? (folderOrder.get(a.folderId) ?? 0) : -1
  const folderB = b.folderId ? (folderOrder.get(b.folderId) ?? 0) : -1

  return folderA - folderB || a.sortOrder - b.sortOrder || a.createdAt.localeCompare(b.createdAt)
}

/** 只加载目录元数据并排好序，正文在导出时逐章读取。 */
async function loadChapterPlan(work: WriterWork) {
  const [tree, folders] = await Promise.all([
    listDocumentTree(work.id),
    listDocumentFolders(work.id),
  ])

  if (tree.length === 0) {
    throw new Error('这个作品还没有可导出的章节。')
  }

  const folderOrder = new Map(folders.map((folder) => [folder.id, folder.sortOrder]))
  const plan = [...tree].sort((a, b) => compareChapterOrder(a, b, folderOrder))

  return { plan, folderOrder, folders }
}

async function loadChapters(work: WriterWork) {
  const { plan, folderOrder } = await loadChapterPlan(work)
  const chapters: ChapterExport[] = []
  const warnings: string[] = []

  for (const summary of plan) {
    const document = await getDocument(summary.id)
    const converted = serializeDocumentToMarkdown(document.contentJson)

    for (const warning of converted.warnings) {
      warnings.push(`${summary.title}：${warning}`)
    }

    chapters.push({
      title: document.title,
      markdown: converted.markdown.trim(),
      warnings: converted.warnings,
      folderId: document.folderId,
      sortOrder: document.sortOrder,
      createdAt: document.createdAt,
    })
  }

  return { chapters, folderOrder, warnings }
}

function headerLines(work: WriterWork): string[] {
  const lines: string[] = [`# ${work.title}`, '']

  if (work.author) {
    lines.push(`> 作者：${work.author}`, '')
  }

  if (work.description) {
    lines.push(`> ${work.description}`, '')
  }

  return lines
}

/** 合并为一个 Markdown 文件；大作品应使用分章文件夹。 */
export async function exportWriterWork(
  work: WriterWork,
): Promise<WorkExportResult | null> {
  const { chapters, warnings } = await loadChapters(work)
  const parts = headerLines(work)

  for (const chapter of chapters) {
    parts.push(`## ${chapter.title}`, '', chapter.markdown, '')
  }

  const markdown = parts.join('\n')
  const bytes = new TextEncoder().encode(markdown).length

  if (bytes > MAX_EXPORT_BYTES) {
    throw new Error('导出内容超过 5 MB，请改用分章文件夹导出。')
  }

  const path = await save({
    defaultPath: `${sanitizeFilename(work.title)}.md`,
    filters: [{ name: 'Markdown', extensions: ['md'] }],
  })

  if (!path) return null

  await exportMarkdownFile(path, markdown)
  return { path, chapters: chapters.length, warnings }
}

export interface WriterWorkDocxOptions {
  coverPage?: boolean
  includeToc?: boolean
  pageNumbers?: boolean
  headerTitle?: boolean
  marginPreset?: 'normal' | 'narrow' | 'wide'
  bodySizeHalfPoints?: number
  lineSpacing?: number
}

const DOCX_MARGINS: Record<'normal' | 'narrow' | 'wide', number> = {
  normal: 1_440,
  narrow: 720,
  wide: 2_160,
}

/** 导出整本作品为单个 DOCX：作品标题 + 全部活动章节。 */
export async function exportWriterWorkDocx(
  work: WriterWork,
  options: WriterWorkDocxOptions = {},
): Promise<WorkExportResult | null> {
  const { plan, folders } = await loadChapterPlan(work)
  const volumeTitles = Object.fromEntries(
    folders.filter((folder) => folder.parentId === null).map((folder) => [folder.id, folder.name]),
  )
  const path = await save({
    defaultPath: `${sanitizeFilename(work.title)}.docx`,
    filters: [{ name: 'Word 文档', extensions: ['docx'] }],
  })

  if (!path) return null

  const result = await exportDocx({
    path,
    documentIds: plan.map((chapter) => chapter.id),
    title: work.title,
    author: work.author ?? undefined,
    subtitle: work.description ?? undefined,
    volumeTitles,
    includeChapterTitles: true,
    headingOffset: 1,
    pageBreakBetween: true,
    coverPage: options.coverPage ?? false,
    includeToc: options.includeToc ?? false,
    pageNumbers: options.pageNumbers ?? false,
    headerTitle: options.headerTitle ?? false,
    marginTwips: DOCX_MARGINS[options.marginPreset ?? 'normal'],
    bodySizeHalfPoints: options.bodySizeHalfPoints ?? 21,
    lineSpacing: options.lineSpacing ?? 360,
  })

  return {
    path: result.path,
    chapters: result.chapters,
    warnings: result.warnings,
  }
}

/**
 * 导出整本作品为单个 EPUB：作品标题 + 全部活动章节。
 * 分卷写入导航分组，正文由 Rust 按顺序读取。
 */
export async function exportWriterWorkEpub(
  work: WriterWork,
): Promise<WorkExportResult | null> {
  const { plan, folders } = await loadChapterPlan(work)
  const volumeTitles = Object.fromEntries(
    folders.filter((folder) => folder.parentId === null).map((folder) => [folder.id, folder.name]),
  )
  const path = await save({
    defaultPath: `${sanitizeFilename(work.title)}.epub`,
    filters: [{ name: 'EPUB 电子书', extensions: ['epub'] }],
  })

  if (!path) return null

  const result = await exportEpub({
    path,
    documentIds: plan.map((chapter) => chapter.id),
    title: work.title,
    author: work.author ?? undefined,
    volumeTitles,
  })

  return {
    path: result.path,
    chapters: result.chapters,
    warnings: result.warnings,
  }
}

/**
 * 导出为「作品名/0001-章节.md」的分章文件夹。
 * 每次只读取 20 章，避免长作品把全部正文同时放进内存与单次 IPC。
 */
export async function exportWriterWorkFolder(
  work: WriterWork,
): Promise<WorkFolderExportResult | null> {
  const directory = await openDialog({
    directory: true,
    multiple: false,
    title: '选择导出目录',
  })

  if (!directory || Array.isArray(directory)) return null

  const { plan } = await loadChapterPlan(work)
  const folderName = sanitizeFilename(work.title)
  const warnings: string[] = []
  const indexLines = headerLines(work)
  indexLines.push('## 目录', '')

  let files = 0
  let totalBytes = 0
  let targetDirectory = directory

  for (let start = 0; start < plan.length; start += FOLDER_CHUNK_SIZE) {
    const chunk = plan.slice(start, start + FOLDER_CHUNK_SIZE)
    const chunkFiles: Array<{ filename: string; markdown: string }> = []

    for (const [offset, summary] of chunk.entries()) {
      const document = await getDocument(summary.id)
      const converted = serializeDocumentToMarkdown(document.contentJson)

      for (const warning of converted.warnings) {
        warnings.push(`${document.title}：${warning}`)
      }

      const chapterNumber = start + offset + 1
      const number = String(chapterNumber).padStart(4, '0')
      const filename = `${number}-${sanitizeFilename(document.title)}.md`

      chunkFiles.push({
        filename,
        markdown: `# ${document.title}\n\n${converted.markdown.trim()}\n`,
      })
      indexLines.push(`${chapterNumber}. [${document.title}](${encodeURI(filename)})`)
    }

    const result = await exportMarkdownFolder({
      directory,
      folderName,
      files: chunkFiles,
    })

    targetDirectory = result.directory
    files += result.files
    totalBytes += result.bytes

    if (totalBytes > MAX_FOLDER_BYTES) {
      throw new Error('导出内容总大小超过 200 MB，请先拆分作品。')
    }
  }

  const indexMarkdown = indexLines.join('\n') + '\n'
  const indexResult = await exportMarkdownFolder({
    directory,
    folderName,
    files: [{ filename: '0000-目录.md', markdown: indexMarkdown }],
  })

  totalBytes += indexResult.bytes

  if (totalBytes > MAX_FOLDER_BYTES) {
    throw new Error('导出内容总大小超过 200 MB，请先拆分作品。')
  }

  return {
    directory: targetDirectory,
    files: files + indexResult.files,
    warnings,
  }
}

function sanitizeFilename(value: string): string {
  return value.replace(/[\\/:*?"<>|]/g, '_').trim() || '未命名作品'
}
