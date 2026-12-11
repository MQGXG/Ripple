import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { DocxExportResultSchema } from '@/services/ipc/schemas'
import type { DocxExportResult } from '@/types/app'

export interface ExportDocxInput {
  path: string
  /** 按导出顺序排列的章节 ID，正文由 Rust 从数据库读取。 */
  documentIds: string[]
  title?: string
  author?: string
  subtitle?: string
  /** 根文件夹 ID → 卷标题；为空表示不输出卷标题。 */
  volumeTitles?: Record<string, string>
  includeChapterTitles?: boolean
  headingOffset?: number
  pageBreakBetween?: boolean
  /** 封面单独一页。 */
  coverPage?: boolean
  /** 生成目录域。 */
  includeToc?: boolean
  /** 页脚页码。 */
  pageNumbers?: boolean
  /** 页眉显示作品标题。 */
  headerTitle?: boolean
  /** 页边距，twips。 */
  marginTwips?: number
  /** 正文字号，半磅。 */
  bodySizeHalfPoints?: number
  /** 正文行距，240 = 单倍。 */
  lineSpacing?: number
}

export async function exportDocx(input: ExportDocxInput): Promise<DocxExportResult> {
  const raw = await invokeCommand<unknown>(Commands.documentsExportDocx, { input })

  return DocxExportResultSchema.parse(raw)
}

/** 把导出 warning 拼成提示文案；没有 warning 时返回空字符串。 */
export function docxWarningNotice(warnings: string[]): string {
  if (warnings.length === 0) return ''

  const details = warnings.slice(0, 3).join('；')
  const more = warnings.length > 3 ? ' 等' : ''

  return `；${warnings.length} 处格式可能丢失（${details}${more}）`
}
