import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { noticeFor, notify } from '@/composables/useNotice'
import type { ContentColorSettings, TermHighlight } from '@/types/app'

const mocks = vi.hoisted(() => ({
  list: vi.fn(),
  create: vi.fn(),
  update: vi.fn(),
  remove: vi.fn(),
  exportFile: vi.fn(),
  importFile: vi.fn(),
  getSettings: vi.fn(),
  saveSettings: vi.fn(),
}))

vi.mock('@/features/reader/services/termHighlights', () => ({
  defaultContentColorSettings: {
    enabled: false,
    quote: true,
    bracket: true,
    punctuation: true,
    number: true,
    english: true,
    marker: true,
    quoteColor: '#000000',
    bracketColor: '#000000',
    punctuationColor: '#000000',
    numberColor: '#000000',
    englishColor: '#000000',
    markerColor: '#000000',
  },
  listTermHighlights: mocks.list,
  createTermHighlight: mocks.create,
  updateTermHighlight: mocks.update,
  deleteTermHighlight: mocks.remove,
  exportTermHighlights: mocks.exportFile,
  importTermHighlights: mocks.importFile,
  getContentColorSettings: mocks.getSettings,
  saveContentColorSettings: mocks.saveSettings,
}))

import { useReaderTermHighlights } from '@/features/reader/composables/useReaderTermHighlights'

function group(id: string, terms: string[], color = 'yellow'): TermHighlight {
  return {
    id,
    bookId: null,
    color,
    terms,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
  }
}

function settings(enabled: boolean): ContentColorSettings {
  return {
    enabled,
    quote: true,
    bracket: true,
    punctuation: true,
    number: true,
    english: true,
    marker: true,
    quoteColor: '#000000',
    bracketColor: '#000000',
    punctuationColor: '#000000',
    numberColor: '#000000',
    englishColor: '#000000',
    markerColor: '#000000',
  }
}

function setup(confirmAction?: (message: string) => boolean) {
  const applyColoring = vi.fn()

  return {
    applyColoring,
    bridge: useReaderTermHighlights({
      bookId: ref('book-1'),
      applyColoring,
      confirmAction,
    }),
  }
}

describe('useReaderTermHighlights', () => {
  beforeEach(() => {
    mocks.list.mockReset().mockResolvedValue([group('g1', ['观澜'])])
    mocks.create.mockReset().mockResolvedValue(group('g2', ['新词']))
    mocks.update.mockReset().mockResolvedValue(group('g1', ['观澜']))
    mocks.remove.mockReset().mockResolvedValue(undefined)
    mocks.exportFile.mockReset().mockResolvedValue({ count: 2, path: 'a.json' })
    mocks.importFile.mockReset().mockResolvedValue(3)
    mocks.getSettings.mockReset().mockResolvedValue(settings(true))
    mocks.saveSettings.mockReset().mockImplementation(async (next: ContentColorSettings) => next)
  })

  it('loads groups and reapplies coloring', async () => {
    const { bridge, applyColoring } = setup()

    await bridge.load()

    expect(bridge.groups.value.map((item) => item.id)).toEqual(['g1'])
    expect(applyColoring).toHaveBeenCalledOnce()
  })

  it('loads content color settings and falls back to defaults on failure', async () => {
    const { bridge } = setup()

    await bridge.loadSettings()
    expect(bridge.contentColorSettings.value.enabled).toBe(true)

    mocks.getSettings.mockRejectedValueOnce(new Error('boom'))
    await bridge.loadSettings()
    expect(bridge.contentColorSettings.value.enabled).toBe(false)
  })

  it('opens the panel and edit dialogs with expected state', () => {
    const { bridge } = setup()

    bridge.openPanel()
    expect(bridge.panelOpen.value).toBe(true)
    expect(bridge.initialTerms.value).toBe('')

    bridge.openFromSelection('一段很长的选中文字')
    expect(bridge.editOpen.value).toBe(true)
    expect(bridge.editGroup.value).toBeNull()
    expect(bridge.editInitialTerms.value).toBe('一段很长的选中文字')

    bridge.openEdit(group('g1', ['观澜']))
    expect(bridge.editGroup.value?.id).toBe('g1')
  })

  it('deletes a group after confirmation', async () => {
    const confirmAction = vi.fn(() => true)
    const { bridge } = setup(confirmAction)

    await bridge.remove(group('g1', ['观澜']))

    expect(confirmAction).toHaveBeenCalledWith('删除高亮词「观澜」？')
    expect(mocks.remove).toHaveBeenCalledWith('g1')
  })

  it('merges same color and scope groups', async () => {
    const { bridge } = setup(() => true)
    bridge.groups.value = [group('g1', ['甲']), group('g2', ['乙'])]

    await bridge.merge()

    expect(mocks.update).toHaveBeenCalledWith('g1', {
      bookId: null,
      color: 'yellow',
      terms: ['甲', '乙'],
    })
    expect(mocks.remove).toHaveBeenCalledWith('g2')
  })

  it('splits a group into one group per term', async () => {
    const { bridge } = setup(() => true)

    await bridge.split(group('g1', ['甲', '乙']))

    expect(mocks.create).toHaveBeenCalledTimes(2)
    expect(mocks.create).toHaveBeenCalledWith({ bookId: null, color: 'yellow', terms: ['甲'] })
    expect(mocks.create).toHaveBeenCalledWith({ bookId: null, color: 'yellow', terms: ['乙'] })
    expect(mocks.remove).toHaveBeenCalledWith('g1')
  })

  it('exports and imports with notices', async () => {
    notify.clear()
    const { bridge } = setup()

    await bridge.exportFile()
    expect(noticeFor('reader-term')?.message).toBe('已导出 2 组高亮词。')

    await bridge.importFile()
    expect(noticeFor('reader-term')?.message).toBe('已导入 3 组高亮词。')

    notify.clear()
  })

  it('toggles content coloring optimistically then saves', async () => {
    const { bridge, applyColoring } = setup()
    bridge.contentColorSettings.value = settings(false)

    await bridge.toggleColoring()

    expect(mocks.saveSettings).toHaveBeenCalledWith(expect.objectContaining({ enabled: true }))
    expect(bridge.contentColorSettings.value.enabled).toBe(true)
    expect(applyColoring).toHaveBeenCalled()
  })
})
