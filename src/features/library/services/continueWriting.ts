import type { RecentDocument, WriterWork } from '@/types/app'

export interface ContinueWriting {
  workId: string
  documentId: string | null
  workTitle: string
  title: string
  wordCount: number
  updatedAt: string
}

/**
 * 首页「继续写作」的取值规则：
 * 1. 优先最近编辑的章节；
 * 2. 没有章节时回退到最近更新的作品；
 * 3. 都没有返回 null，由页面展示空状态。
 */
export function pickContinueWriting(
  works: WriterWork[],
  recent: RecentDocument[],
): ContinueWriting | null {
  const latest = recent[0]

  if (latest) {
    return {
      workId: latest.workId,
      documentId: latest.id,
      workTitle: latest.workTitle,
      title: latest.title,
      wordCount: latest.wordCount,
      updatedAt: latest.updatedAt,
    }
  }

  const work = [...works].sort((a, b) => b.updatedAt.localeCompare(a.updatedAt))[0]

  if (!work) return null

  return {
    workId: work.id,
    documentId: null,
    workTitle: work.title,
    title: work.title,
    wordCount: work.wordCount,
    updatedAt: work.updatedAt,
  }
}
