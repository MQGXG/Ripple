import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import {
  WriterImportAppendResultSchema,
  WriterImportFinishResultSchema,
  WriterImportPreviewChapterSchema,
  WriterImportPreviewSchema,
  WriterImportResultSchema,
  WriterImportSessionSummarySchema,
  WriterWorkListSchema,
  WriterWorkSchema,
} from '@/services/ipc/schemas'
import type {
  WriterImportAppendResult,
  WriterImportCommitChapter,
  WriterImportFinishResult,
  WriterImportPreview,
  WriterImportPreviewChapter,
  WriterImportResult,
  WriterImportSessionSummary,
  WriterWork,
} from '@/types/app'

export interface WriterWorkDraft {
  title: string
  author?: string | null
  description?: string | null
}

export interface UpdateWriterWorkDraft extends WriterWorkDraft {
  id: string
}

export async function listWriterWorks(
  includeDeleted = false,
  includeHidden = false,
): Promise<WriterWork[]> {
  const raw = await invokeCommand<unknown>(Commands.writerWorksList, {
    input: { includeDeleted, includeHidden },
  })
  return WriterWorkListSchema.parse(raw)
}

export async function createWriterWork(draft: WriterWorkDraft): Promise<WriterWork> {
  const raw = await invokeCommand<unknown>(Commands.writerWorksCreate, {
    input: {
      title: draft.title,
      author: draft.author ?? null,
      description: draft.description ?? null,
    },
  })
  return WriterWorkSchema.parse(raw)
}

export async function updateWriterWork(draft: UpdateWriterWorkDraft): Promise<WriterWork> {
  const raw = await invokeCommand<unknown>(Commands.writerWorksUpdate, {
    input: {
      id: draft.id,
      title: draft.title,
      author: draft.author ?? null,
      description: draft.description ?? null,
    },
  })
  return WriterWorkSchema.parse(raw)
}

export async function deleteWriterWork(id: string): Promise<void> {
  await invokeCommand<void>(Commands.writerWorksDelete, { id })
}

export async function restoreWriterWork(id: string): Promise<WriterWork> {
  const raw = await invokeCommand<unknown>(Commands.writerWorksRestore, { id })
  return WriterWorkSchema.parse(raw)
}

export async function setWriterWorkCover(
  id: string,
  sourcePath: string,
): Promise<WriterWork> {
  const raw = await invokeCommand<unknown>(Commands.writerWorksSetCover, {
    input: { id, sourcePath },
  })
  return WriterWorkSchema.parse(raw)
}

export async function clearWriterWorkCover(id: string): Promise<WriterWork> {
  const raw = await invokeCommand<unknown>(Commands.writerWorksClearCover, { id })
  return WriterWorkSchema.parse(raw)
}

export async function setWriterWorkHidden(
  id: string,
  hidden: boolean,
): Promise<WriterWork> {
  const raw = await invokeCommand<unknown>(Commands.writerWorksSetHidden, {
    input: { id, hidden },
  })
  return WriterWorkSchema.parse(raw)
}

export async function moveWriterWorkToGroup(
  id: string,
  groupId: string | null,
): Promise<WriterWork> {
  const raw = await invokeCommand<unknown>(Commands.writerWorksMoveToGroup, {
    input: { id, groupId },
  })
  return WriterWorkSchema.parse(raw)
}

export async function purgeWriterWork(id: string): Promise<void> {
  await invokeCommand<void>(Commands.writerWorksPurge, { id })
}

export async function reorderWriterDesk(
  items: Array<{ kind: 'work' | 'group'; id: string }>,
): Promise<void> {
  await invokeCommand<void>(Commands.writerDeskReorder, {
    input: { items },
  })
}

/** 解析整本书，返回章节文本，由前端转换成 TipTap。 */
export async function prepareWriterImport(path: string): Promise<WriterImportPreview> {
  const raw = await invokeCommand<unknown>(Commands.writerImportPrepare, {
    input: { path },
  })
  return WriterImportPreviewSchema.parse(raw)
}

/** 开始分批导入会话：解析一次源文件，后续按批读取。 */
export async function beginWriterImport(
  path: string,
  workId?: string | null,
): Promise<WriterImportSessionSummary> {
  const raw = await invokeCommand<unknown>(Commands.writerImportBegin, {
    input: {
      path,
      ...(workId ? { workId } : {}),
    },
  })
  return WriterImportSessionSummarySchema.parse(raw)
}

/** 读取一批章节预览。 */
export async function readWriterImportBatch(
  sessionId: string,
  offset: number,
  limit = 50,
): Promise<WriterImportPreviewChapter[]> {
  const raw = await invokeCommand<unknown>(Commands.writerImportReadBatch, {
    input: { sessionId, offset, limit },
  })
  return WriterImportPreviewChapterSchema.array().parse(raw)
}

/** 取消分批导入并清理暂存目录。 */
export async function cancelWriterImport(sessionId: string): Promise<void> {
  await invokeCommand<void>(Commands.writerImportCancel, {
    input: { sessionId },
  })
}

/** 暂存一批已转换章节；提交前不会写数据库。 */
export async function stageWriterImportBatch(
  sessionId: string,
  chapters: WriterImportCommitChapter[],
): Promise<number> {
  return invokeCommand<number>(Commands.writerImportStageBatch, {
    input: { sessionId, chapters },
  })
}

/** 一次性事务提交暂存章节，新建作品或追加到目标作品。 */
export async function finishWriterImport(input: {
  sessionId: string
  title: string
  author?: string | null
  description?: string | null
}): Promise<WriterImportFinishResult> {
  const raw = await invokeCommand<unknown>(Commands.writerImportFinish, {
    input: {
      sessionId: input.sessionId,
      title: input.title,
      author: input.author ?? null,
      description: input.description ?? null,
    },
  })
  return WriterImportFinishResultSchema.parse(raw)
}

/** 在一个事务内创建作品、章节与初始版本。 */
export async function commitWriterImport(input: {
  title: string
  author?: string | null
  description?: string | null
  chapters: WriterImportCommitChapter[]
  sourcePath?: string | null
}): Promise<WriterImportResult> {
  const raw = await invokeCommand<unknown>(Commands.writerImportCommit, {
    input: {
      title: input.title,
      author: input.author ?? null,
      description: input.description ?? null,
      chapters: input.chapters,
      ...(input.sourcePath ? { sourcePath: input.sourcePath } : {}),
    },
  })
  return WriterImportResultSchema.parse(raw)
}

/** 追加章节到现有作品；排序从当前末尾继续。 */
export async function appendWriterImport(input: {
  workId: string
  chapters: WriterImportCommitChapter[]
  sourcePath?: string | null
}): Promise<WriterImportAppendResult> {
  const raw = await invokeCommand<unknown>(Commands.writerImportAppend, {
    input: {
      workId: input.workId,
      chapters: input.chapters,
      ...(input.sourcePath ? { sourcePath: input.sourcePath } : {}),
    },
  })
  return WriterImportAppendResultSchema.parse(raw)
}
