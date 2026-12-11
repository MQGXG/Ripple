import type { RecentDocument, WriterWork } from '@/types/app'

export interface ContinueWriting {
  workId: string
  documentId: string | null
  workTitle: string
  title: string
  wordCount: number
  updatedAt: string
  coverPath: string | null
  author: string | null
  chapterCount: number
  volumeCount: number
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
    const work = works.find((item) => item.id === latest.workId)

    return {
      workId: latest.workId,
      documentId: latest.id,
      workTitle: latest.workTitle,
      title: latest.title,
      wordCount: latest.wordCount,
      updatedAt: latest.updatedAt,
      coverPath: work?.coverPath ?? null,
      author: work?.author ?? null,
      chapterCount: work?.chapterCount ?? 0,
      volumeCount: work?.volumeCount ?? 0,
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
    coverPath: work.coverPath,
    author: work.author,
    chapterCount: work.chapterCount,
    volumeCount: work.volumeCount,
  }
}
