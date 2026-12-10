import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const { prepareChapterExport, writeChapterExport, save } = vi.hoisted(() => ({
  prepareChapterExport: vi.fn(),
  writeChapterExport: vi.fn(),
  save: vi.fn(),
}))

vi.mock('@/features/writer/services/chapterExport', () => ({
  prepareChapterExport,
  writeChapterExport,
}))

vi.mock('@/platform/dialog', () => ({ save }))

import { useChapterExport } from '@/features/writer/composables/useChapterExport'
import type { DocumentSummary } from '@/types/app'

function documentSummary(id: string, title: string): DocumentSummary {
  return {
    id,
    workId: 'work-1',
    folderId: null,
    title,
    wordCount: 10,
    revision: 0,
    sortOrder: 0,
    preview: '',
    createdAt: '2026-12-10T10:00:00Z',
    updatedAt: '2026-12-10T15:00:00Z',
    deletedAt: null,
  }
}

function createExport(options: Partial<Parameters<typeof useChapterExport>[0]> = {}) {
  return useChapterExport({
    activeDocument: () => documentSummary('d1', '当前章'),
    ensureSaved: vi.fn(async () => true),
    commitTitle: vi.fn(async () => true),
    flushBody: vi.fn(async () => undefined),
    isBodyDirty: () => false,
    sanitizeFilename: (value) => value.replace(/[\\/:*?"<>|]/g, '_'),
    ...options,
  })
}

describe('useChapterExport', () => {
  beforeEach(() => {
    prepareChapterExport.mockReset()
    writeChapterExport.mockReset()
    save.mockReset()
  })

  afterEach(() => {
    vi.restoreAllMocks()
  })

  it('导出非当前章节时不触发落盘，直接打开弹窗', async () => {
    const ensureSaved = vi.fn(async () => true)
    const exportState = createExport({ ensureSaved })

    await exportState.openExport(documentSummary('d2', '第二章'))

    expect(ensureSaved).not.toHaveBeenCalled()
    expect(exportState.open.value).toBe(true)
    expect(exportState.target.value?.id).toBe('d2')
  })

  it('导出当前章节时先落盘，取消保存则不打开', async () => {
    const ensureSaved = vi.fn(async () => false)
    const exportState = createExport({ ensureSaved })

    await exportState.openExport(documentSummary('d1', '当前章'))

    expect(ensureSaved).toHaveBeenCalledTimes(1)
    expect(exportState.open.value).toBe(false)
  })

  it('标题保存失败时提示并终止导出', async () => {
    const exportState = createExport({ commitTitle: vi.fn(async () => false) })
    await exportState.openExport(documentSummary('d1', '当前章'))

    await exportState.confirm({ filename: '当前章', format: 'md' })

    expect(exportState.error.value).toBe('标题尚未保存成功，已取消导出。')
    expect(prepareChapterExport).not.toHaveBeenCalled()
  })

  it('正文仍有未保存修改时提示并终止导出', async () => {
    const exportState = createExport({ isBodyDirty: () => true })
    await exportState.openExport(documentSummary('d1', '当前章'))

    await exportState.confirm({ filename: '当前章', format: 'md' })

    expect(exportState.error.value).toBe('正文尚未保存成功，已取消导出。')
    expect(prepareChapterExport).not.toHaveBeenCalled()
  })

  it('导出成功后写入文件并关闭弹窗', async () => {
    prepareChapterExport.mockResolvedValue({ content: '# 内容', warnings: [] })
    save.mockResolvedValue('C:/tmp/第二章.md')
    const exportState = createExport()
    await exportState.openExport(documentSummary('d2', '第二章'))

    await exportState.confirm({ filename: '第二章', format: 'md' })

    expect(prepareChapterExport).toHaveBeenCalledWith('d2', 'md')
    expect(save).toHaveBeenCalledWith({
      defaultPath: '第二章.md',
      filters: [{ name: 'Markdown', extensions: ['md'] }],
    })
    expect(writeChapterExport).toHaveBeenCalledWith('C:/tmp/第二章.md', 'md', '# 内容')
    expect(exportState.open.value).toBe(false)
    expect(exportState.saving.value).toBe(false)
  })

  it('导出警告未确认时放弃保存', async () => {
    prepareChapterExport.mockResolvedValue({ content: '正文', warnings: ['图片已降级'] })
    save.mockResolvedValue('C:/tmp/第二章.txt')
    vi.spyOn(window, 'confirm').mockReturnValue(false)
    const exportState = createExport()
    await exportState.openExport(documentSummary('d2', '第二章'))

    await exportState.confirm({ filename: '第二章', format: 'txt' })

    expect(window.confirm).toHaveBeenCalled()
    expect(save).not.toHaveBeenCalled()
    expect(writeChapterExport).not.toHaveBeenCalled()
    expect(exportState.open.value).toBe(true)
  })
})
