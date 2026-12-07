import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import {
  WriterWorkGroupListSchema,
  WriterWorkGroupSchema,
} from '@/services/ipc/schemas'
import type { WriterWorkGroup } from '@/types/app'

export async function listWriterWorkGroups(
  includeHidden = false,
): Promise<WriterWorkGroup[]> {
  const raw = await invokeCommand<unknown>(Commands.writerWorkGroupsList, {
    input: { includeHidden },
  })
  return WriterWorkGroupListSchema.parse(raw)
}

export async function createWriterWorkGroup(name: string): Promise<WriterWorkGroup> {
  const raw = await invokeCommand<unknown>(Commands.writerWorkGroupsCreate, {
    input: { name },
  })
  return WriterWorkGroupSchema.parse(raw)
}

export async function renameWriterWorkGroup(
  id: string,
  name: string,
): Promise<WriterWorkGroup> {
  const raw = await invokeCommand<unknown>(Commands.writerWorkGroupsRename, {
    input: { id, name },
  })
  return WriterWorkGroupSchema.parse(raw)
}

export async function setWriterWorkGroupHidden(
  id: string,
  hidden: boolean,
): Promise<WriterWorkGroup> {
  const raw = await invokeCommand<unknown>(Commands.writerWorkGroupsSetHidden, {
    input: { id, hidden },
  })
  return WriterWorkGroupSchema.parse(raw)
}

export async function deleteWriterWorkGroup(id: string): Promise<void> {
  await invokeCommand<void>(Commands.writerWorkGroupsDelete, { id })
}
