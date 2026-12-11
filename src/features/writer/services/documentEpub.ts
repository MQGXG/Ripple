import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { EpubExportResultSchema } from '@/services/ipc/schemas'
import type { EpubExportResult } from '@/types/app'

export interface ExportEpubInput {
  path: string
  /** 按导出顺序排列的章节 ID，正文由 Rust 从数据库读取。 */
  documentIds: string[]
  title?: string
  author?: string
  /** 根文件夹 ID → 卷标题；为空表示不分组。 */
  volumeTitles?: Record<string, string>
}

export async function exportEpub(input: ExportEpubInput): Promise<EpubExportResult> {
  const raw = await invokeCommand<unknown>(Commands.documentsExportEpub, { input })

  return EpubExportResultSchema.parse(raw)
}
