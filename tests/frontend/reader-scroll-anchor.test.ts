import { beforeEach, describe, expect, it, vi } from 'vitest'

const fake = vi.hoisted(() => {
  const state: {
    containers: HTMLElement[]
    options: Record<string, unknown>[]
    renditions: unknown[]
  } = { containers: [], options: [], renditions: [] }

  const createRendition = (container: HTMLElement, options: Record<string, unknown>) => {
    const epubContainer = document.createElement('div')
    container.appendChild(epubContainer)
    state.containers.push(epubContainer)
    state.options.push(options)

    const rendition = {
      manager: {
        container: epubContainer,
        prepend: vi.fn(),
      },
      spread: vi.fn(),
      on: vi.fn(),
      display: vi.fn(async () => {}),
      destroy: vi.fn(),
      currentLocation: vi.fn(() => null),
      getContents: vi.fn(() => []),
      themes: {
        registerCss: vi.fn(),
        select: vi.fn(),
        update: vi.fn(),
      },
    }
    state.renditions.push(rendition)
    return rendition
  }

  const book = {
    ready: Promise.resolve(),
    loaded: { navigation: Promise.resolve({ toc: [] }) },
    locations: {
      generate: vi.fn(async () => []),
      length: vi.fn(() => 0),
      percentageFromCfi: vi.fn(() => 0),
      cfiFromPercentage: vi.fn(() => ''),
    },
    spine: { spineItems: [] },
    renderTo: vi.fn(createRendition),
    destroy: vi.fn(),
  }

  return { state, book }
})

vi.mock('epubjs', () => ({
  default: vi.fn(() => fake.book),
}))

describe('EpubReaderAdapter 连续滚动', () => {
  beforeEach(() => {
    fake.state.containers.length = 0
    fake.state.options.length = 0
    fake.state.renditions.length = 0
    fake.book.renderTo.mockClear()
    fake.book.destroy.mockClear()
  })

  it('滚动阅读禁用容器滚动锚定，避免 prepend 补偿叠加', async () => {
    const { EpubReaderAdapter } = await import('@/features/reader/services/readerAdapter')
    const adapter = new EpubReaderAdapter()
    const host = document.createElement('div')

    await adapter.open('asset://books/a.epub', host, { flow: 'scrolled' })

    expect(fake.state.options[0]).toMatchObject({ flow: 'scrolled', manager: 'continuous' })
    expect(fake.state.containers[0].style.overflowAnchor).toBe('none')
    expect(adapter.scrollElement()).toBe(fake.state.containers[0])
    adapter.destroy()
  })

  it('翻页切换到滚动阅读后同样禁用滚动锚定', async () => {
    const { EpubReaderAdapter } = await import('@/features/reader/services/readerAdapter')
    const adapter = new EpubReaderAdapter()
    const host = document.createElement('div')

    await adapter.open('asset://books/a.epub', host, { flow: 'paginated' })
    expect(fake.state.containers[0].style.overflowAnchor).toBe('')

    await adapter.setFlow('scrolled')

    expect(fake.state.options.at(-1)).toMatchObject({ flow: 'scrolled', manager: 'continuous' })
    expect(fake.state.containers.at(-1)?.style.overflowAnchor).toBe('none')
    adapter.destroy()
  })
})
