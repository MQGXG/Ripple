import { beforeEach, describe, expect, it, vi } from 'vitest'
import { Commands } from '@/services/ipc/commands'

const { invokeCommand } = vi.hoisted(() => ({
  invokeCommand: vi.fn(),
}))

vi.mock('@/services/ipc/invoke', () => ({ invokeCommand }))

import {
  listDeletedBooks,
  purgeAllDeletedBooks,
  purgeBook,
  restoreBook,
} from '@/features/library/services/books'

describe('书库回收站', () => {
  beforeEach(() => {
    invokeCommand.mockReset()
  })

  it('读取回收站列表并校验字段', async () => {
    invokeCommand.mockResolvedValueOnce([
      {
        id: 'book-1',
        title: '观澜',
        authors: ['作者'],
        format: 'epub',
        coverPath: null,
        deletedAt: '2026-01-01T00:00:00Z',
        fileSize: 1024,
      },
    ])

    const books = await listDeletedBooks()

    expect(invokeCommand).toHaveBeenCalledWith(Commands.booksListDeleted)
    expect(books[0]?.title).toBe('观澜')
  })

  it('恢复与彻底删除使用对应命令', async () => {
    invokeCommand.mockResolvedValue(undefined)

    await restoreBook('book-1')
    await purgeBook('book-1')

    expect(invokeCommand).toHaveBeenNthCalledWith(1, Commands.booksRestore, {
      id: 'book-1',
    })
    expect(invokeCommand).toHaveBeenNthCalledWith(2, Commands.booksPurge, {
      id: 'book-1',
    })
  })

  it('清空回收站返回删除数量', async () => {
    invokeCommand.mockResolvedValueOnce(3)

    expect(await purgeAllDeletedBooks()).toBe(3)
    expect(invokeCommand).toHaveBeenCalledWith(Commands.booksPurgeAll)
  })
})
