import { describe, expect, it } from 'vitest'

import {
  compareChapterOrder,
  type ChapterOrderKey,
} from '@/features/writer/services/workExport'

const folderOrder = new Map([
  ['folder-1', 0],
  ['folder-2', 1],
])

function chapter(
  sortOrder: number,
  folderId: string | null,
  createdAt = '2026-01-01T00:00:00Z',
): ChapterOrderKey {
  return { folderId, sortOrder, createdAt }
}

describe('compareChapterOrder', () => {
  it('先按文件夹顺序排列，未分组章节排在最前', () => {
    const ordered = [chapter(0, 'folder-2'), chapter(0, 'folder-1'), chapter(0, null)].sort(
      (a, b) => compareChapterOrder(a, b, folderOrder),
    )

    expect(ordered.map((item) => item.folderId)).toEqual([null, 'folder-1', 'folder-2'])
  })

  it('同一文件夹内按手动排序而不是更新时间排列', () => {
    const ordered = [
      chapter(2, 'folder-1', '2026-01-01T00:00:00Z'),
      chapter(0, 'folder-1', '2026-01-03T00:00:00Z'),
      chapter(1, 'folder-1', '2026-01-02T00:00:00Z'),
    ].sort((a, b) => compareChapterOrder(a, b, folderOrder))

    expect(ordered.map((item) => item.sortOrder)).toEqual([0, 1, 2])
  })

  it('排序值相同时用创建时间兜底', () => {
    const ordered = [
      chapter(0, null, '2026-01-02T00:00:00Z'),
      chapter(0, null, '2026-01-01T00:00:00Z'),
    ].sort((a, b) => compareChapterOrder(a, b, folderOrder))

    expect(ordered.map((item) => item.createdAt)).toEqual([
      '2026-01-01T00:00:00Z',
      '2026-01-02T00:00:00Z',
    ])
  })
})
