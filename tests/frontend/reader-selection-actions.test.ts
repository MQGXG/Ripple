import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { noticeFor } from '@/composables/useNotice'
import { defaultReaderPreferences } from '@/features/reader/services/readerPreferences'
import { useReaderNotice } from '@/features/reader/composables/useReaderNotice'
import { useReaderSelectionActions } from '@/features/reader/composables/useReaderSelectionActions'

describe('useReaderNotice', () => {
  beforeEach(() => vi.useFakeTimers())
  afterEach(() => vi.useRealTimers())

  it('shows a notice and clears it after the duration', () => {
    const { notice, showNotice } = useReaderNotice(100)

    showNotice('已复制')
    expect(notice.value).toBe('已复制')

    vi.advanceTimersByTime(100)
    expect(notice.value).toBeNull()
  })

  it('replaces the pending timer and clears on cleanup', () => {
    const { notice, showNotice, cleanup } = useReaderNotice(100)

    showNotice('第一条')
    showNotice('第二条')
    cleanup()

    expect(notice.value).toBeNull()
    vi.advanceTimersByTime(100)
    expect(notice.value).toBeNull()
  })

  it('uses the error role and a longer duration for failures', () => {
    const { notice, showNotice, cleanup } = useReaderNotice(100)

    showNotice('复制失败', 'error')
    expect(notice.value).toBe('复制失败')
    expect(noticeFor('reader')?.kind).toBe('error')

    vi.advanceTimersByTime(100)
    expect(notice.value).toBe('复制失败')

    cleanup()
    expect(notice.value).toBeNull()
  })
})

function setup() {
  const selection = ref<{ text: string; locator: { type: 'text'; chapter: number; offset: number } } | null>({
    text: '观澜',
    locator: { type: 'text', chapter: 0, offset: 3 },
  })
  const showNotice = vi.fn()
  const cancelSelection = vi.fn()
  const openSearch = vi.fn()
  const setSearchQuery = vi.fn()
  const runSearch = vi.fn(async () => {})

  const bridge = useReaderSelectionActions({
    selection,
    preferences: ref({ ...defaultReaderPreferences, copyWithCitation: false }),
    bookTitle: () => '观澜',
    locatorLabel: () => '第一章',
    currentLabel: () => '第一章',
    locatorOf: (selected) => selected.locator ?? null,
    cancelSelection,
    showNotice,
    openSearch,
    setSearchQuery,
    runSearch,
  })

  return {
    selection,
    showNotice,
    cancelSelection,
    openSearch,
    setSearchQuery,
    runSearch,
    bridge,
  }
}

describe('useReaderSelectionActions', () => {
  beforeEach(() => {
    Object.assign(navigator, {
      clipboard: { writeText: vi.fn(async () => {}) },
    })
  })

  it('copies plain text when citation is disabled', async () => {
    const { bridge, showNotice, cancelSelection } = setup()

    await bridge.copySelection()

    expect(navigator.clipboard.writeText).toHaveBeenCalledWith('观澜')
    expect(showNotice).toHaveBeenCalledWith('已复制', 'success')
    expect(cancelSelection).toHaveBeenCalledOnce()
  })

  it('copies a formatted citation when enabled', async () => {
    const { showNotice } = setup()
    const actions = useReaderSelectionActions({
      selection: ref({ text: '观澜', locator: { type: 'text', chapter: 0, offset: 3 } }),
      preferences: ref({ ...defaultReaderPreferences, copyWithCitation: true }),
      bookTitle: () => '观澜',
      locatorLabel: () => '第一章',
      currentLabel: () => '第一章',
      locatorOf: (selected) => selected.locator ?? null,
      cancelSelection: vi.fn(),
      showNotice,
      openSearch: vi.fn(),
      setSearchQuery: vi.fn(),
      runSearch: vi.fn(async () => {}),
    })

    await actions.copySelection()

    expect(navigator.clipboard.writeText).toHaveBeenCalledWith(
      expect.stringContaining('《观澜》'),
    )
    expect(showNotice).toHaveBeenCalledWith('已复制引用', 'success')
  })

  it('opens search with the selected text', () => {
    const { bridge, openSearch, setSearchQuery, runSearch, cancelSelection } = setup()

    bridge.searchSelection()

    expect(openSearch).toHaveBeenCalledOnce()
    expect(setSearchQuery).toHaveBeenCalledWith('观澜')
    expect(runSearch).toHaveBeenCalledOnce()
    expect(cancelSelection).toHaveBeenCalledOnce()
  })

  it('copies a citation and reports failure', async () => {
    const { bridge, showNotice } = setup()

    await bridge.copyCitation()
    expect(showNotice).toHaveBeenCalledWith('已复制引用', 'success')

    ;(navigator.clipboard.writeText as ReturnType<typeof vi.fn>).mockRejectedValueOnce(
      new Error('denied'),
    )
    await bridge.copyCitation()
    expect(showNotice).toHaveBeenCalledWith('复制失败', 'error')
  })
})
