import { Commands } from '@/services/ipc/commands'
import { invokeCommand } from '@/services/ipc/invoke'
import { SearchResultListSchema } from '@/services/ipc/schemas'
import type { SearchResult } from '@/types/app'

export async function searchAll(query: string, limit = 20): Promise<SearchResult[]> {
  const raw = await invokeCommand<unknown>(Commands.searchAll, {
    input: { query, limit },
  })
  return SearchResultListSchema.parse(raw)
}
