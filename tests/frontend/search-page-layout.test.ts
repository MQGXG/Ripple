import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const { searchAll, push } = vi.hoisted(() => ({
  searchAll: vi.fn(),
  push: vi.fn(),
}))

vi.mock('@/features/search/services/search', () => ({ searchAll }))
vi.mock('vue-router', () => ({ useRouter: () => ({ push }) }))

import SearchResultIcon from '@/features/search/components/SearchResultIcon.vue'
import SearchPage from '@/features/search/pages/SearchPage.vue'
import type { SearchResultKind } from '@/types/app'

function documentResult(index: number) {
  return {
    kind: 'document' as const,
    id: `doc-${index}`,
    title: `章节 ${index}`,
    snippet: `第 ${index} 章摘录`,
    matchCount: 1,
    bookId: null,
    workId: 'work-1',
    documentId: `doc-${index}`,
  }
}

function bookResult(index: number) {
  return {
    kind: 'book' as const,
    id: `book-${index}`,
    title: `书籍 ${index}`,
    snippet: '',
    matchCount: 1,
    bookId: `book-${index}`,
    workId: null,
    documentId: null,
  }
}

function anyResult(kind: SearchResultKind, index: number) {
  return {
    kind,
    id: `${kind}-${index}`,
    title: `${kind} ${index}`,
    snippet: '',
    matchCount: 1,
    bookId: null,
    workId: null,
    documentId: null,
  }
}

function hitCount(wrapper: ReturnType<typeof mount>) {
  return wrapper.findAll('[data-search-active]').length
}

async function search(wrapper: ReturnType<typeof mount>, value: string) {
  await wrapper.get('input[type="search"]').setValue(value)
  await vi.advanceTimersByTimeAsync(500)
  await flushPromises()
}

describe('SearchPage 结果布局', () => {
  beforeEach(() => {
    vi.useFakeTimers()
    searchAll.mockReset()
    push.mockReset()
  })

  afterEach(() => {
    vi.useRealTimers()
  })

  it('长列表只挂载首批，可继续显示更多', async () => {
    searchAll.mockResolvedValue([
      ...Array.from({ length: 60 }, (_, index) => documentResult(index)),
      bookResult(1),
    ])

    const wrapper = mount(SearchPage)
    await search(wrapper, '路')

    expect(wrapper.text()).toContain('共 61 条结果')
    expect(hitCount(wrapper)).toBe(30)
    expect(wrapper.text()).toContain('继续显示（还有 31 条）')

    await wrapper
      .findAll('button')
      .find((button) => button.text().includes('继续显示'))!
      .trigger('click')

    expect(hitCount(wrapper)).toBe(60)
  })

  it('按入口筛选，只显示该入口下的结果', async () => {
    searchAll.mockResolvedValue([
      documentResult(0),
      documentResult(1),
      bookResult(1),
      bookResult(2),
    ])

    const wrapper = mount(SearchPage)
    await search(wrapper, '书')

    expect(hitCount(wrapper)).toBe(4)
    expect(wrapper.text()).toContain('章节 0')

    const entry = wrapper.findAll('[aria-pressed]').find((item) => item.text().includes('书库'))
    await entry!.trigger('click')

    expect(hitCount(wrapper)).toBe(2)
    expect(wrapper.text()).not.toContain('章节 0')
    expect(wrapper.text()).toContain('书籍 1')
    expect(entry!.attributes('aria-pressed')).toBe('true')
    expect(wrapper.findAll('[data-search-section]')).toHaveLength(1)
  })

  it('命中片段高亮，并显示命中数、类别名与分类图标', async () => {
    searchAll.mockResolvedValue([
      { ...documentResult(0), snippet: '夜色里路过旧桥，又路过了巷口', matchCount: 3 },
    ])

    const wrapper = mount(SearchPage)
    await search(wrapper, '路')

    expect(
      wrapper
        .get('[data-search-active]')
        .findAll('mark')
        .map((mark) => mark.text()),
    ).toEqual(['路', '路'])
    expect(wrapper.findAll('mark')).toHaveLength(2)
    expect(wrapper.text()).toContain('3 处')
    expect(wrapper.text()).toContain('写作章节')
    expect(wrapper.findAllComponents(SearchResultIcon).length).toBeGreaterThan(0)
  })

  it('没有结果时用品牌文案', async () => {
    searchAll.mockResolvedValue([])

    const wrapper = mount(SearchPage)
    await search(wrapper, '未见')

    expect(wrapper.text()).toContain('未见其澜。换个词试试。')
  })

  it('更换关键词后重置筛选与选中态', async () => {
    searchAll.mockResolvedValue([documentResult(0), bookResult(1)])

    const wrapper = mount(SearchPage)
    await search(wrapper, '路')

    const entry = wrapper.findAll('[aria-pressed]').find((item) => item.text().includes('书库'))
    await entry!.trigger('click')
    expect(hitCount(wrapper)).toBe(1)

    await wrapper.get('input[type="search"]').trigger('keydown', { key: 'ArrowDown' })
    expect(wrapper.findAll('[data-search-active="true"]').length).toBe(1)

    await search(wrapper, '龙')

    expect(hitCount(wrapper)).toBe(2)
    expect(wrapper.findAll('[data-search-active="true"]').length).toBe(0)
    expect(wrapper.findAll('[aria-pressed="true"]').map((item) => item.text())).toEqual(['全部 2'])
  })

  it('方向键选择并按 Enter 打开结果', async () => {
    searchAll.mockResolvedValue([documentResult(0), documentResult(1)])

    const wrapper = mount(SearchPage)
    await search(wrapper, '路')

    const input = wrapper.get('input[type="search"]')
    await input.trigger('keydown', { key: 'ArrowDown' })
    await input.trigger('keydown', { key: 'ArrowDown' })
    await input.trigger('keydown', { key: 'Enter' })

    expect(push).toHaveBeenCalledWith({
      name: 'writer-work',
      params: { workId: 'work-1' },
      query: { document: 'doc-1' },
    })
  })

  it('按每类上限取结果，触及上限时提示换词', async () => {
    searchAll.mockResolvedValue(Array.from({ length: 50 }, (_, index) => documentResult(index)))

    const wrapper = mount(SearchPage)
    await search(wrapper, '路')

    expect(searchAll).toHaveBeenCalledWith('路', 50)
    expect(wrapper.text()).toContain('每类先看 50 条，换个更具体的词能看到更多')
    expect(hitCount(wrapper)).toBe(30)
  })

  it('目录按 5 个入口 + 全部收敛，7 类结果归入 5 段', async () => {
    searchAll.mockResolvedValue(
      (['document', 'memo', 'character', 'book', 'chapter', 'excerpt', 'note'] as const).map(
        (kind) => anyResult(kind, 0),
      ),
    )

    const wrapper = mount(SearchPage)
    await search(wrapper, '路')

    expect(
      wrapper
        .get('[data-search-groups]')
        .findAll('button')
        .map((item) => item.text()),
    ).toEqual(['全部 7', '写作章节 1', '备忘录 1', '角色 1', '书库 2', '摘录与笔记 2'])

    const sections = wrapper.findAll('[data-search-section]')
    expect(sections).toHaveLength(5)
    expect(sections[0].text()).toContain('写作章节')
    expect(sections[3].text()).toContain('书库')
    expect(sections[3].text()).toContain('2 条')
    expect(sections[4].text()).toContain('摘录与笔记')
    expect(sections[4].text()).toContain('2 条')
  })

  it('范围说明按 5 个入口组织，输入提示覆盖备忘录、角色与作者', () => {
    searchAll.mockResolvedValue([])
    const wrapper = mount(SearchPage)

    const description = wrapper.get('header p').text()
    for (const label of ['书库', '写作章节', '备忘录', '角色', '摘录与笔记']) {
      expect(description).toContain(label)
    }

    const placeholder = wrapper.get('input[type="search"]').attributes('placeholder') ?? ''
    expect(placeholder).toContain('备忘录')
    expect(placeholder).toContain('角色')
    expect(placeholder).toContain('作者')
  })

  it('空态是检索台：与结果态共用目录骨架，并给出 5 个可点范围', () => {
    searchAll.mockResolvedValue([])
    const wrapper = mount(SearchPage)

    expect(
      wrapper
        .get('[data-search-groups]')
        .findAll('button')
        .map((item) => item.text()),
    ).toEqual(['全部', '写作章节', '备忘录', '角色', '书库', '摘录与笔记'])
    expect(wrapper.get('[data-search-welcome]').text()).toContain('输入关键词开始搜索')
    expect(wrapper.findAll('[data-search-scope]')).toHaveLength(5)
    expect(wrapper.text()).toContain('点一个范围可以只在该范围内查找')
  })

  it('检索台预选范围后，输入结果只落在该入口', async () => {
    searchAll.mockResolvedValue([documentResult(0), bookResult(1)])

    const wrapper = mount(SearchPage)
    const scope = wrapper
      .findAll('[data-search-scope]')
      .find((item) => item.text().includes('书库'))!
    await scope.trigger('click')

    expect(scope.attributes('aria-pressed')).toBe('true')

    await search(wrapper, '路')

    expect(hitCount(wrapper)).toBe(1)
    expect(wrapper.text()).toContain('书籍 1')
    expect(wrapper.text()).not.toContain('章节 0')
  })

  it('分批渲染时段头仍显示该入口总条数', async () => {
    searchAll.mockResolvedValue([
      ...Array.from({ length: 40 }, (_, index) => documentResult(index)),
      bookResult(1),
    ])

    const wrapper = mount(SearchPage)
    await search(wrapper, '路')

    expect(hitCount(wrapper)).toBe(30)
    const sections = wrapper.findAll('[data-search-section]')
    expect(sections).toHaveLength(2)
    expect(sections[0].text()).toContain('写作章节')
    expect(sections[0].text()).toContain('40 条')
    expect(sections[1].text()).toContain('书库')
    expect(sections[1].text()).toContain('1 条')
  })
})
