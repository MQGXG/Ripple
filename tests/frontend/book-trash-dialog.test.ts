import fs from 'node:fs'
import path from 'node:path'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'

const { listDeletedBooks } = vi.hoisted(() => ({
  listDeletedBooks: vi.fn(),
}))

vi.mock('@/features/library/services/books', () => ({
  listDeletedBooks,
  purgeAllDeletedBooks: vi.fn(),
  purgeBook: vi.fn(),
  restoreBook: vi.fn(),
}))

import BookTrashDialog from '@/features/library/components/BookTrashDialog.vue'

const read = (file: string) => fs.readFileSync(path.resolve(file), 'utf8')

describe('回收站浮层尺寸与可访问性', () => {
  afterEach(() => {
    document.body.innerHTML = ''
    vi.restoreAllMocks()
  })

  it('书库回收站使用对话框语义，Esc 可关闭', async () => {
    listDeletedBooks.mockReset().mockResolvedValue([])
    const wrapper = mount(BookTrashDialog, {
      attachTo: document.body,
      props: { open: true },
    })
    await flushPromises()

    const dialog = wrapper.find('[role="dialog"]')
    expect(dialog.exists()).toBe(true)
    expect(dialog.attributes('aria-modal')).toBe('true')
    expect(dialog.attributes('aria-labelledby')).toBe('book-trash-title')
    expect(wrapper.find('#book-trash-title').exists()).toBe(true)

    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }))
    expect(wrapper.emitted('close')).toBeTruthy()

    wrapper.unmount()
  })

  it('两个回收站浮层宽度与高度上限对齐管理列表场景', () => {
    const bookTrash = read('src/features/library/components/BookTrashDialog.vue')
    const writerTrash = read('src/features/writer/components/WriterTrashDialog.vue')

    expect(bookTrash).toContain('max-w-3xl')
    expect(bookTrash).toContain('max-h-[86vh]')
    expect(writerTrash).toContain('max-w-[860px]')
  })
})
