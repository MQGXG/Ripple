import { describe, expect, it } from 'vitest'
import { clampPercentage, flattenToc } from '@/features/reader/services/readerUtils'
import { BookFileSchema, ReadingProgressSchema } from '@/services/ipc/schemas'

describe('reader helpers', () => {
  it('clamps progress into the 0..1 range', () => {
    expect(clampPercentage(-1)).toBe(0)
    expect(clampPercentage(0.42)).toBe(0.42)
    expect(clampPercentage(2)).toBe(1)
    expect(clampPercentage(Number.NaN)).toBe(0)
  })

  it('flattens nested toc items with levels', () => {
    const toc = flattenToc([
      {
        id: 'a',
        href: 'a.xhtml',
        label: ' 第一章 ',
        subitems: [{ id: 'b', href: 'b.xhtml', label: '第一节' }],
      },
      { id: 'c', href: 'c.xhtml', label: '第二章' },
    ])

    expect(toc).toEqual([
      { id: 'a', label: '第一章', href: 'a.xhtml', level: 0 },
      { id: 'b', label: '第一节', href: 'b.xhtml', level: 1 },
      { id: 'c', label: '第二章', href: 'c.xhtml', level: 0 },
    ])
  })

  it('accepts book file and reading progress payloads', () => {
    const file = {
      id: 'file-1',
      bookId: 'book-1',
      relativePath: 'books/book-1/sample.epub',
      originalFilename: 'sample.epub',
      fileFormat: 'epub',
      mimeType: 'application/epub+zip',
      fileSize: 1024,
      fileHash: 'abc',
      importedAt: '2026-01-01T00:00:00Z',
    }
    const progress = {
      bookId: 'book-1',
      locatorJson: '{"type":"epub","cfi":"epubcfi(/6/2)"}',
      progressPercent: 0.42,
      lastReadAt: '2026-01-01T00:00:00Z',
      updatedAt: '2026-01-01T00:00:00Z',
    }

    expect(BookFileSchema.parse(file)).toEqual(file)
    expect(ReadingProgressSchema.parse(progress)).toEqual(progress)
    expect(ReadingProgressSchema.safeParse({ ...progress, progressPercent: 1.5 }).success).toBe(
      false,
    )
  })
})
