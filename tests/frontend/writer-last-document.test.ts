import { beforeEach, describe, expect, it, vi } from 'vitest'

const { getSetting, setSetting } = vi.hoisted(() => ({
  getSetting: vi.fn<(key: string) => string | null>(),
  setSetting: vi.fn<(key: string, value: string) => void>(),
}))

vi.mock('@/services/settings', () => ({
  getSetting,
  setSetting,
  SettingsKeys: { writerLastDocument: 'ui.writer.lastDocuments' },
}))

import { ref } from 'vue'
import { useWriterLastDocument } from '@/features/writer/composables/useWriterLastDocument'
import {
  MAX_LAST_DOCUMENTS,
  parseLastDocuments,
  pickResumeDocument,
  recallLastDocument,
  rememberLastDocument,
} from '@/features/writer/services/lastDocuments'
import type { DocumentSummary } from '@/types/app'

describe('码字台上次章节记忆', () => {
  beforeEach(() => {
    getSetting.mockReset().mockReturnValue(null)
    setSetting.mockReset()
  })

  it('解析映射，忽略非法 JSON 与空值', () => {
    expect(parseLastDocuments(null)).toEqual({})
    expect(parseLastDocuments('not-json')).toEqual({})
    expect(parseLastDocuments('[]')).toEqual({})
    expect(parseLastDocuments('{"w1":"d1","w2":"","w3":123,"":"d4"}')).toEqual({ w1: 'd1' })
  })

  it('记住每个作品上次打开的章节并写入设置', () => {
    getSetting.mockReturnValue('{"w1":"d1"}')

    rememberLastDocument('w1', 'd2')
    expect(setSetting).toHaveBeenLastCalledWith(
      'ui.writer.lastDocuments',
      JSON.stringify({ w1: 'd2' }),
    )

    getSetting.mockReturnValue('{"w1":"d2"}')
    rememberLastDocument('w2', 'd9')
    expect(setSetting).toHaveBeenLastCalledWith(
      'ui.writer.lastDocuments',
      JSON.stringify({ w1: 'd2', w2: 'd9' }),
    )

    getSetting.mockReturnValue(
      (setSetting.mock.calls.at(-1) as [string, string])[1],
    )
    expect(recallLastDocument('w1')).toBe('d2')
    expect(recallLastDocument('missing')).toBeNull()
  })

  it('映射超过上限时移除最久未使用的作品记录', () => {
    const existing: Record<string, string> = {}
    for (let index = 0; index < MAX_LAST_DOCUMENTS; index += 1) {
      existing[`w${index}`] = `d${index}`
    }
    getSetting.mockReturnValue(JSON.stringify(existing))

    rememberLastDocument('new-work', 'new-doc')

    const saved = JSON.parse(
      (setSetting.mock.calls.at(-1) as [string, string])[1],
    ) as Record<string, string>
    expect(Object.keys(saved)).toHaveLength(MAX_LAST_DOCUMENTS)
    expect(saved.w0).toBeUndefined()
    expect(saved['new-work']).toBe('new-doc')
  })

  it('恢复章节时优先命中记录，其次回退到最近更新的章节', () => {
    const documents = [
      { id: 'old', updatedAt: '2026-01-01T00:00:00Z', sortOrder: 0 },
      { id: 'latest', updatedAt: '2026-03-01T00:00:00Z', sortOrder: 2 },
      { id: 'middle', updatedAt: '2026-02-01T00:00:00Z', sortOrder: 1 },
    ]

    expect(pickResumeDocument(documents, 'old')?.id).toBe('old')
    expect(pickResumeDocument(documents, 'deleted-id')?.id).toBe('latest')
    expect(pickResumeDocument(documents, null)?.id).toBe('latest')
    expect(pickResumeDocument([], 'old')).toBeNull()
  })

  it('openPreferred 优先路由指定章节，失败后回退记录与最近章节', async () => {
    const openDocumentInWork = vi.fn(
      async (id: string) => id === 'route-doc' || id === 'remembered' || id === 'latest',
    )
    const documents = ref([
      { id: 'remembered', updatedAt: '2026-01-01T00:00:00Z', sortOrder: 0 },
      { id: 'latest', updatedAt: '2026-02-01T00:00:00Z', sortOrder: 1 },
    ] as unknown as DocumentSummary[])
    const activeDocument = ref<DocumentSummary | null>(null)
    getSetting.mockReturnValue(JSON.stringify({ 'work-1': 'remembered' }))
    const bridge = useWriterLastDocument('work-1', {
      documents,
      activeDocument,
      openDocumentInWork,
    })

    await bridge.openPreferred('route-doc')
    expect(openDocumentInWork).toHaveBeenLastCalledWith('route-doc', 'work-1')

    // 路由章节无效时，回退到记录的章节。
    openDocumentInWork.mockClear()
    await bridge.openPreferred('missing')
    expect(openDocumentInWork).toHaveBeenLastCalledWith('remembered', 'work-1')

    // 记录已不在活动章节列表时，回退到最近更新的章节。
    documents.value = [
      { id: 'latest', updatedAt: '2026-02-01T00:00:00Z', sortOrder: 1 },
    ] as unknown as DocumentSummary[]
    openDocumentInWork.mockClear()
    await bridge.openPreferred(null)
    expect(openDocumentInWork).toHaveBeenLastCalledWith('latest', 'work-1')
  })
})
