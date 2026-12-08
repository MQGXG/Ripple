import { open as openDialog, save } from '@/platform/dialog'
import { listDocumentFolders } from '@/features/writer/services/documentFolders'
import {
  exportMarkdownFile,
  exportMarkdownFolder,
} from '@/features/writer/services/documentMarkdown'
import { getDocument, listDocuments } from '@/features/writer/services/documents'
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
const MAX_FOLDER_BYTES = 50 * 1024 * 1024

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

async function loadChapters(work: WriterWork) {
  const [documents, folders] = await Promise.all([
    listDocuments({ workId: work.id, status: 'active', limit: 500 }),
    listDocumentFolders(work.id),
  ])

  if (documents.length === 0) {
    throw new Error('这个作品还没有可导出的章节。')
  }

  if (documents.length >= 500) {
    throw new Error('作品章节达到 500 章，暂不支持一次导出，请先拆分作品。')
  }

  const folderOrder = new Map(folders.map((folder) => [folder.id, folder.sortOrder]))
  const ordered = [...documents].sort((a, b) => compareChapterOrder(a, b, folderOrder))

  const chapters: ChapterExport[] = []
  const warnings: string[] = []

  for (const summary of ordered) {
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

/** 合并为一个 Markdown 文件。 */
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

/** 导出为「作品名/0001-章节.md」的分章文件夹。 */
export async function exportWriterWorkFolder(
  work: WriterWork,
): Promise<WorkFolderExportResult | null> {
  const directory = await openDialog({
    directory: true,
    multiple: false,
    title: '选择导出目录',
  })

  if (!directory || Array.isArray(directory)) return null

  const { chapters, warnings } = await loadChapters(work)
  const files: Array<{ filename: string; markdown: string }> = []
  const indexLines = headerLines(work)

  indexLines.push('## 目录', '')

  chapters.forEach((chapter, index) => {
    const number = String(index + 1).padStart(4, '0')
    const filename = `${number}-${sanitizeFilename(chapter.title)}.md`

    files.push({
      filename,
      markdown: `# ${chapter.title}\n\n${chapter.markdown}\n`,
    })
    indexLines.push(`${index + 1}. [${chapter.title}](${encodeURI(filename)})`)
  })

  files.unshift({
    filename: '0000-目录.md',
    markdown: indexLines.join('\n') + '\n',
  })

  const totalBytes = files.reduce(
    (sum, file) => sum + new TextEncoder().encode(file.markdown).length,
    0,
  )

  if (totalBytes > MAX_FOLDER_BYTES) {
    throw new Error('导出内容总大小超过 50 MB，请先拆分作品。')
  }

  const result = await exportMarkdownFolder({
    directory,
    folderName: sanitizeFilename(work.title),
    files,
  })

  return {
    directory: result.directory,
    files: result.files,
    warnings,
  }
}

function sanitizeFilename(value: string): string {
  return value.replace(/[\\/:*?"<>|]/g, '_').trim() || '未命名作品'
}
