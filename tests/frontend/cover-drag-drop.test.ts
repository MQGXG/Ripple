/* eslint-disable vue/one-component-per-file */
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, nextTick, ref } from 'vue'

const mocks = vi.hoisted(() => ({
  handler: null as
    | ((event: {
        type: 'enter' | 'over' | 'drop' | 'leave'
        paths: string[]
        position: { x: number; y: number } | null
      }) => void)
    | null,
  unlisten: vi.fn(),
  open: vi.fn(),
  invokeCommand: vi.fn(),
  setBookCover: vi.fn(),
  clearBookCover: vi.fn(),
  getBookDetail: vi.fn(),
  getBookFiles: vi.fn(),
  getBookChapters: vi.fn(),
  updateBook: vi.fn(),
  deleteBook: vi.fn(),
  exportBookFile: vi.fn(),
}))

vi.mock('@/platform/dragDrop', () => ({
  onFileDrop: vi.fn(
    async (
      handler: (event: {
        type: 'enter' | 'over' | 'drop' | 'leave'
        paths: string[]
        position: { x: number; y: number } | null
      }) => void,
    ) => {
      mocks.handler = handler
      return mocks.unlisten
    },
  ),
}))

vi.mock('@/platform/dialog', () => ({ open: mocks.open, save: vi.fn() }))
vi.mock('@/services/ipc/assets', () => ({ libraryAssetUrl: (path: string) => path }))
vi.mock('@/services/ipc/invoke', () => ({
  invokeCommand: mocks.invokeCommand,
  toIpcError: (cause: unknown) => ({
    message: cause instanceof Error ? cause.message : String(cause),
  }),
}))
vi.mock('@/services/ipc/commands', () => ({
  Commands: {
    booksGet: 'books_get',
    booksGetFiles: 'books_get_files',
    readerGetProgress: 'reader_get_progress',
    booksDelete: 'books_delete',
  },
}))
vi.mock('@/services/ipc/schemas', () => ({
  BookDetailSchema: { parse: (value: unknown) => value },
  BookFileListSchema: { parse: (value: unknown) => value },
  ReadingProgressSchema: { parse: (value: unknown) => value },
}))
vi.mock('@/features/library/services/bookCovers', () => ({
  setBookCover: mocks.setBookCover,
  clearBookCover: mocks.clearBookCover,
}))
vi.mock('@/features/library/services/books', () => ({
  getBookDetail: mocks.getBookDetail,
  getBookFiles: mocks.getBookFiles,
  getBookChapters: mocks.getBookChapters,
  updateBook: mocks.updateBook,
  deleteBook: mocks.deleteBook,
  exportBookFile: mocks.exportBookFile,
  readableBookFile: vi.fn(() => null),
  bookFileFilter: vi.fn(() => ({ name: '书籍', extensions: ['epub'] })),
}))
vi.mock('vue-router', async () => {
  const vue = await import('vue')
  return {
    useRoute: () => ({ params: { id: 'book-1' } }),
    useRouter: () => ({ push: vi.fn() }),
    RouterLink: vue.defineComponent({
      setup(_, { slots }) {
        return () => vue.h('a', slots.default?.())
      },
    }),
  }
})

import { notices, notify } from '@/composables/useNotice'
import { isOverFileDropZone, useFileDropZone } from '@/composables/useFileDropZone'
import BookDetailOverlay from '@/features/library/components/BookDetailOverlay.vue'
import BookDetailPage from '@/features/library/pages/BookDetailPage.vue'
import WriterWorkDialog from '@/features/writer/components/WriterWorkDialog.vue'

const COVER_MESSAGE = '封面只支持 PNG、JPG、WebP 图片'

const bookDetail = {
  id: 'book-1',
  title: '观澜',
  subtitle: null,
  authors: [],
  publisher: null,
  publishedAt: null,
  language: null,
  description: null,
  coverPath: null,
  isFavorite: false,
  format: 'epub',
  createdAt: '2026-01-01T00:00:00Z',
  updatedAt: '2026-01-01T00:00:00Z',
}

function stubDropRect(element: Element): void {
  element.getBoundingClientRect = () =>
    ({
      x: 100,
      y: 100,
      left: 100,
      top: 100,
      right: 200,
      bottom: 220,
      width: 100,
      height: 120,
      toJSON: () => ({}),
    }) as DOMRect
}

async function emitDrop(
  type: 'enter' | 'over' | 'drop' | 'leave',
  paths: string[] = [],
  position: { x: number; y: number } | null = { x: 150, y: 150 },
): Promise<void> {
  mocks.handler?.({ type, paths, position })
  await nextTick()
}

beforeEach(() => {
  notify.clear()
  mocks.handler = null
  mocks.unlisten.mockClear()
  mocks.open.mockReset()
  mocks.invokeCommand.mockReset()
  mocks.setBookCover.mockReset()
  mocks.clearBookCover.mockReset()
  mocks.getBookDetail.mockReset()
  mocks.getBookFiles.mockReset()
  mocks.getBookChapters.mockReset()
  mocks.getBookDetail.mockResolvedValue(bookDetail)
  mocks.getBookFiles.mockResolvedValue([])
  mocks.getBookChapters.mockResolvedValue([])
  mocks.setBookCover.mockResolvedValue({ ...bookDetail, coverPath: 'covers/new.png' })
  mocks.invokeCommand.mockImplementation(async (command: string) => {
    if (command === 'books_get') return bookDetail
    if (command === 'books_get_files') return []
    if (command === 'reader_get_progress') return null
    return null
  })
})

afterEach(() => {
  document.body.innerHTML = ''
})

describe('useFileDropZone', () => {
  it('仅在目标区域内高亮并响应 drop，卸载后注销区域', async () => {
    const onDrop = vi.fn()
    const target = ref<HTMLElement | null>(null)
    const Harness = defineComponent({
      setup() {
        const { dragOver } = useFileDropZone({ target, onDrop })
        return () =>
          h(
            'div',
            {
              ref: (el: unknown) => {
                target.value = el as HTMLElement | null
              },
              'data-file-drop-zone': 'cover',
              class: dragOver.value ? 'ring' : '',
            },
            '封面',
          )
      },
    })
    const wrapper = mount(Harness, { attachTo: document.body })
    await flushPromises()
    const element = wrapper.element as HTMLElement
    stubDropRect(element)

    await emitDrop('enter', ['/tmp/a.png'], { x: 150, y: 150 })
    expect(wrapper.classes()).toContain('ring')
    expect(isOverFileDropZone({ x: 150, y: 150 })).toBe(true)
    expect(isOverFileDropZone({ x: 10, y: 10 })).toBe(false)

    await emitDrop('over', ['/tmp/a.png'], { x: 10, y: 10 })
    expect(wrapper.classes()).not.toContain('ring')

    await emitDrop('drop', ['/tmp/a.png'], { x: 150, y: 150 })
    expect(onDrop).toHaveBeenCalledWith(['/tmp/a.png'])
    expect(isOverFileDropZone({ x: 150, y: 150 })).toBe(true)

    wrapper.unmount()
    expect(isOverFileDropZone({ x: 150, y: 150 })).toBe(false)
  })

  it('关闭时不高亮且不接收 drop', async () => {
    const onDrop = vi.fn()
    const target = ref<HTMLElement | null>(null)
    const enabled = ref(false)
    const Harness = defineComponent({
      setup() {
        useFileDropZone({ target, enabled, onDrop })
        return () => h('div', { ref: target }, '封面')
      },
    })
    const wrapper = mount(Harness, { attachTo: document.body })
    await flushPromises()
    stubDropRect(wrapper.element)

    await emitDrop('enter', ['/tmp/a.png'])
    await emitDrop('drop', ['/tmp/a.png'])

    expect(wrapper.classes()).not.toContain('ring')
    expect(onDrop).not.toHaveBeenCalled()
    wrapper.unmount()
  })
})

describe('封面拖拽添加', () => {
  it('书籍详情浮层拖入图片后更新封面并提示', async () => {
    const wrapper = mount(BookDetailOverlay, {
      attachTo: document.body,
      props: { bookId: 'book-1', groupName: '未分组' },
    })
    await flushPromises()
    const zone = wrapper.find('[data-file-drop-zone="cover"]')
    stubDropRect(zone.element)

    await emitDrop('enter', ['/tmp/cover.png'])
    expect(wrapper.text()).toContain('松开设为封面')

    await emitDrop('drop', ['/tmp/cover.png'])
    await flushPromises()

    expect(mocks.setBookCover).toHaveBeenCalledWith('book-1', '/tmp/cover.png')
    expect(notices.value.map((item) => item.message)).toContain('封面已更新')
    expect(wrapper.emitted('changed')).toHaveLength(1)
    wrapper.unmount()
  })

  it('书籍详情页拖入非图片文件时提示且不更新封面', async () => {
    const wrapper = mount(BookDetailPage, { attachTo: document.body })
    await flushPromises()
    const zone = wrapper.find('[data-file-drop-zone="cover"]')
    stubDropRect(zone.element)

    await emitDrop('drop', ['/tmp/readme.txt'])
    await flushPromises()

    expect(mocks.setBookCover).not.toHaveBeenCalled()
    expect(notices.value.map((item) => item.message)).toContain(COVER_MESSAGE)
    wrapper.unmount()
  })

  it('书籍详情页拖入图片后调用封面服务', async () => {
    const wrapper = mount(BookDetailPage, { attachTo: document.body })
    await flushPromises()
    const zone = wrapper.find('[data-file-drop-zone="cover"]')
    stubDropRect(zone.element)

    await emitDrop('drop', ['/tmp/other.txt', '/tmp/cover.webp'])
    await flushPromises()

    expect(mocks.setBookCover).toHaveBeenCalledWith('book-1', '/tmp/cover.webp')
    wrapper.unmount()
  })

  it('作品编辑弹窗拖入图片后作为待保存封面，非图片给出提示', async () => {
    const wrapper = mount(WriterWorkDialog, {
      attachTo: document.body,
      props: { open: true, mode: 'create' },
    })
    await flushPromises()
    const zone = wrapper.find('[data-file-drop-zone="cover"]')
    stubDropRect(zone.element)

    await emitDrop('enter', ['/tmp/cover.jpg'])
    expect(wrapper.text()).toContain('松开设为封面')

    await emitDrop('drop', ['/tmp/cover.jpg'])
    expect(wrapper.text()).toContain('已选择封面，保存后生效')

    await emitDrop('drop', ['/tmp/notes.txt'])
    expect(notices.value.map((item) => item.message)).toContain(COVER_MESSAGE)

    await wrapper.find('input[placeholder="例如：山河故人"]').setValue('新作品')
    const submit = wrapper.findAll('button').find((button) => button.text() === '确定')
    await submit?.trigger('click')

    expect(wrapper.emitted('submit')?.[0]?.[0]).toMatchObject({
      title: '新作品',
      coverSourcePath: '/tmp/cover.jpg',
    })
    wrapper.unmount()
  })
})
