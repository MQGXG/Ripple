import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import {
  WriterImportPreviewSchema,
  WriterImportResultSchema,
  WriterWorkListSchema,
  WriterWorkSchema,
} from '@/services/ipc/schemas'
import type {
  WriterImportCommitChapter,
  WriterImportPreview,
  WriterImportResult,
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

/** 在一个事务内创建作品、章节与初始版本。 */
export async function commitWriterImport(input: {
  title: string
  author?: string | null
  description?: string | null
  chapters: WriterImportCommitChapter[]
}): Promise<WriterImportResult> {
  const raw = await invokeCommand<unknown>(Commands.writerImportCommit, {
    input: {
      title: input.title,
      author: input.author ?? null,
      description: input.description ?? null,
      chapters: input.chapters,
    },
  })
  return WriterImportResultSchema.parse(raw)
}
